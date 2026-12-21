mod theme;

use eframe::egui;
use egui::{Color32, FontId, RichText, Stroke, Vec2};
use rfd::FileDialog;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 860.0])
            .with_min_inner_size([980.0, 640.0])
            .with_title("CoreIDE"),
        ..Default::default()
    };
    eframe::run_native(
        "CoreIDE",
        options,
        Box::new(|cc| Ok(Box::new(CoreIdeApp::new(cc)))),
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Settings {
    seed_color: [u8; 3],
    dark_mode: bool,
    font_size: f32,
    line_numbers: bool,
    word_wrap: bool,
    tab_size: usize,
    show_sidebar: bool,
    show_bottom_panel: bool,
    #[serde(default = "default_true")]
    auto_detect_language: bool,
    #[serde(default)]
    recent_files: Vec<String>,
    #[serde(default)]
    account: AccountState,
}

fn default_true() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            seed_color: [122, 162, 247],
            dark_mode: true,
            font_size: 14.0,
            line_numbers: true,
            word_wrap: false,
            tab_size: 4,
            show_sidebar: true,
            show_bottom_panel: true,
            auto_detect_language: true,
            recent_files: Vec::new(),
            account: AccountState::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct AccountState {
    signed_in: bool,
    email: String,
    display_name: String,
    status: String,
    last_sync: String,
}

#[derive(Debug, Clone)]
struct EditorTab {
    title: String,
    path: Option<PathBuf>,
    content: String,
    dirty: bool,
    language: String,
    cursor_line: usize,
    cursor_col: usize,
}

impl EditorTab {
    fn from_path(path: PathBuf) -> std::io::Result<Self> {
        let content = fs::read_to_string(&path)?;
        let title = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("untitled")
            .to_string();
        let language = detect_language(&path, &content);
        Ok(Self {
            title,
            path: Some(path),
            content,
            dirty: false,
            language,
            cursor_line: 1,
            cursor_col: 1,
        })
    }

    fn untitled(index: usize) -> Self {
        Self {
            title: format!("untitled-{index}.rs"),
            path: None,
            content: String::from(
                "// Добро пожаловать в CoreIDE\nfn main() {\n    println!(\"Привет из CoreIDE!\");\n}\n",
            ),
            dirty: false,
            language: "Rust".to_string(),
            cursor_line: 1,
            cursor_col: 1,
        }
    }

    fn line_count(&self) -> usize {
        self.content.lines().count().max(1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BottomTab {
    Terminal,
    Problems,
    Output,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SidebarTab {
    Explorer,
    Settings,
    Account,
}

struct CoreIdeApp {
    settings: Settings,
    tabs: Vec<EditorTab>,
    active_tab: usize,
    status: String,
    syntax_set: SyntaxSet,
    theme_set: ThemeSet,
    new_file_counter: usize,
    bottom_tab: BottomTab,
    sidebar_tab: SidebarTab,
    command_input: String,
    command_hint: String,
    settings_dirty: bool,
    last_settings_save_ms: u64,
}

impl CoreIdeApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let syntax_set = SyntaxSet::load_defaults_newlines();
        let theme_set = ThemeSet::load_defaults();
        let (settings, settings_msg) = load_settings();
        let mut app = Self {
            settings,
            tabs: vec![EditorTab::untitled(1)],
            active_tab: 0,
            status: settings_msg,
            syntax_set,
            theme_set,
            new_file_counter: 1,
            bottom_tab: BottomTab::Output,
            sidebar_tab: SidebarTab::Explorer,
            command_input: String::new(),
            command_hint: String::from(
                "Команды: help, open, save, new, settings, account, theme dark/light, font +/-, wrap, sidebar, panel, sync",
            ),
            settings_dirty: false,
            last_settings_save_ms: now_ms(),
        };

        // Try open README for nicer first impression
        if let Ok(tab) = EditorTab::from_path(PathBuf::from("README.md")) {
            app.tabs.insert(0, tab);
            app.active_tab = 0;
        }
        // Open recent files from settings (only existing, avoid duplicates)
        let recent = app.settings.recent_files.clone();
        for p in recent.iter().rev().take(3) {
            let pb = PathBuf::from(p);
            if pb.exists() && !app.tabs.iter().any(|t| t.path.as_ref() == Some(&pb)) {
                if let Ok(tab) = EditorTab::from_path(pb) {
                    app.tabs.push(tab);
                }
            }
        }
        if app.active_tab >= app.tabs.len() {
            app.active_tab = 0;
        }
        app
    }

    fn theme(&self) -> theme::MaterialTheme {
        theme::MaterialTheme::from_seed(self.settings.seed_color, self.settings.dark_mode)
    }

    fn active_tab(&self) -> Option<&EditorTab> {
        self.tabs.get(self.active_tab)
    }

    fn mark_settings_dirty(&mut self) {
        self.settings_dirty = true;
    }

    fn persist_settings(&mut self, force: bool) {
        let now = now_ms();
        if !self.settings_dirty && !force {
            return;
        }
        if !force && now.saturating_sub(self.last_settings_save_ms) < 800 {
            return;
        }
        match save_settings(&self.settings) {
            Ok(path) => {
                self.settings_dirty = false;
                self.last_settings_save_ms = now;
                if force {
                    self.status = format!("Настройки сохранены: {}", path.display());
                }
            }
            Err(e) => {
                self.status = format!("Ошибка сохранения настроек: {e}");
                self.last_settings_save_ms = now;
            }
        }
    }

    fn push_recent_file(&mut self, path: &Path) {
        let s = path.to_string_lossy().to_string();
        self.settings.recent_files.retain(|x| x != &s);
        self.settings.recent_files.insert(0, s);
        if self.settings.recent_files.len() > 12 {
            self.settings.recent_files.truncate(12);
        }
        self.mark_settings_dirty();
    }

    fn open_file_dialog(&mut self) {
        if let Some(path) = FileDialog::new().pick_file() {
            self.open_path(path);
        }
    }

    fn open_path(&mut self, path: PathBuf) {
        if let Some((idx, _)) = self
            .tabs
            .iter()
            .enumerate()
            .find(|(_, t)| t.path.as_ref() == Some(&path))
        {
            self.active_tab = idx;
            self.status = format!("Уже открыт: {}", path.display());
            return;
        }
        match EditorTab::from_path(path.clone()) {
            Ok(tab) => {
                self.status = format!("Открыт файл: {}", path.display());
                self.push_recent_file(&path);
                self.tabs.push(tab);
                self.active_tab = self.tabs.len() - 1;
            }
            Err(e) => self.status = format!("Ошибка открытия: {e}"),
        }
    }

    fn save_active(&mut self) {
        let Some(tab_index) = self.tabs.get(self.active_tab).map(|_| self.active_tab) else {
            return;
        };
        let (path, content, language_was) = {
            let tab = &self.tabs[tab_index];
            (tab.path.clone(), tab.content.clone(), tab.language.clone())
        };

        let path = if let Some(p) = path {
            p
        } else {
            let Some(tab) = self.tabs.get(tab_index) else { return; };
            let Some(p) = FileDialog::new().set_file_name(&tab.title).save_file() else {
                return;
            };
            p
        };

        match fs::write(&path, &content) {
            Ok(_) => {
                let detected = detect_language(&path, &content);
                if let Some(tab) = self.tabs.get_mut(tab_index) {
                    tab.dirty = false;
                    tab.path = Some(path.clone());
                    tab.title = path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("untitled")
                        .to_string();
                    if self.settings.auto_detect_language || tab.language == "Plain Text" || language_was == "Plain Text" {
                        tab.language = detected;
                    }
                }
                self.push_recent_file(&path);
                self.status = format!("Сохранено: {}", path.display());
            }
            Err(e) => self.status = format!("Ошибка сохранения: {e}"),
        }
    }

    fn new_tab(&mut self) {
        self.new_file_counter += 1;
        self.tabs.push(EditorTab::untitled(self.new_file_counter));
        self.active_tab = self.tabs.len() - 1;
        self.status = "Создан новый файл".to_string();
    }

    fn close_tab(&mut self, idx: usize) {
        if self.tabs.len() <= 1 {
            return;
        }
        if idx >= self.tabs.len() {
            return;
        }
        self.tabs.remove(idx);
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        } else if self.active_tab > idx {
            self.active_tab -= 1;
        }
    }

    fn execute_command(&mut self, raw: &str) {
        let cmd = raw.trim();
        if cmd.is_empty() {
            return;
        }
        let lower = cmd.to_lowercase();
        match lower.as_str() {
            "help" | "?" => {
                self.status = "Команды: open/save/new/settings/account/theme dark|light/font +/-/wrap/sidebar/panel/sync".into();
                self.command_hint = "Подсказка: попробуйте 'theme light', 'font +', 'open', 'sync'".into();
            }
            "settings" | "настройки" => {
                self.sidebar_tab = SidebarTab::Settings;
                self.settings.show_sidebar = true;
                self.status = "Открыты настройки".into();
            }
            "account" | "аккаунт" => {
                self.sidebar_tab = SidebarTab::Account;
                self.settings.show_sidebar = true;
                self.status = "Открыта панель аккаунта".into();
            }
            "new" | "новый" => self.new_tab(),
            "open" | "открыть" => self.open_file_dialog(),
            "save" | "сохранить" => self.save_active(),
            "theme dark" | "dark" | "тема тёмная" | "тема темная" => {
                self.settings.dark_mode = true;
                self.mark_settings_dirty();
                self.status = "Включена тёмная тема".into();
            }
            "theme light" | "light" | "тема светлая" => {
                self.settings.dark_mode = false;
                self.mark_settings_dirty();
                self.status = "Включена светлая тема".into();
            }
            "font +" | "font+" => {
                self.settings.font_size = (self.settings.font_size + 1.0).min(28.0);
                self.mark_settings_dirty();
                self.status = format!("Размер шрифта: {}", self.settings.font_size as i32);
            }
            "font -" | "font-" => {
                self.settings.font_size = (self.settings.font_size - 1.0).max(10.0);
                self.mark_settings_dirty();
                self.status = format!("Размер шрифта: {}", self.settings.font_size as i32);
            }
            "wrap" => {
                self.settings.word_wrap = !self.settings.word_wrap;
                self.mark_settings_dirty();
                self.status = format!("Перенос строк: {}", if self.settings.word_wrap { "вкл" } else { "выкл" });
            }
            "sidebar" => {
                self.settings.show_sidebar = !self.settings.show_sidebar;
                self.mark_settings_dirty();
                self.status = format!("Боковая панель: {}", if self.settings.show_sidebar { "вкл" } else { "выкл" });
            }
            "panel" => {
                self.settings.show_bottom_panel = !self.settings.show_bottom_panel;
                self.mark_settings_dirty();
                self.status = format!("Нижняя панель: {}", if self.settings.show_bottom_panel { "вкл" } else { "выкл" });
            }
            "sync" | "синхронизировать" => {
                self.sync_account_stub();
            }
            _ => {
                self.status = format!("Неизвестная команда: {cmd}");
                self.command_hint = "Введите 'help' для списка команд".into();
            }
        }
    }

    fn sync_account_stub(&mut self) {
        if !self.settings.account.signed_in {
            self.settings.account.status = "Не выполнен вход".to_string();
            self.status = "Синхронизация недоступна: выполните вход в аккаунт".into();
            return;
        }
        self.settings.account.last_sync = now_human_timestamp();
        self.settings.account.status = "Синхронизировано (локальная заглушка)".to_string();
        self.mark_settings_dirty();
        self.status = "Синхронизация завершена (локальная заглушка)".into();
    }
}

impl eframe::App for CoreIdeApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.persist_settings(true);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let t = self.theme();
        apply_material_style(ctx, &t, self.settings.font_size);

        // Keyboard shortcuts
        let (ctrl_s, ctrl_o, ctrl_n, ctrl_tab) = ctx.input(|i| {
            (
                i.modifiers.command && i.key_pressed(egui::Key::S),
                i.modifiers.command && i.key_pressed(egui::Key::O),
                i.modifiers.command && i.key_pressed(egui::Key::N),
                i.modifiers.command && i.key_pressed(egui::Key::Tab),
            )
        });
        if ctrl_s {
            self.save_active();
        }
        if ctrl_o {
            self.open_file_dialog();
        }
        if ctrl_n {
            self.new_tab();
        }
        if ctrl_tab && !self.tabs.is_empty() {
            self.active_tab = (self.active_tab + 1) % self.tabs.len();
        }

        // Top bar
        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(t.glass)
                    .inner_margin(egui::Margin::symmetric(12, 10))
                    .stroke(Stroke::new(1.0_f32, t.glass_border)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("◈ CoreIDE").size(20.0).strong().color(t.primary));
                    ui.add_space(10.0);
                    if material_button(ui, "Новый", &t, true).clicked() {
                        self.new_tab();
                    }
                    if material_button(ui, "Открыть", &t, false).clicked() {
                        self.open_file_dialog();
                    }
                    if material_button(ui, "Сохранить", &t, false).clicked() {
                        self.save_active();
                    }

                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.label(RichText::new("Команда").color(t.on_surface_variant));
                    let cmd_resp = ui.add(
                        egui::TextEdit::singleline(&mut self.command_input)
                            .desired_width(280.0)
                            .hint_text("help / open / theme dark / font +"),
                    );
                    let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if cmd_resp.lost_focus() && enter_pressed {
                        let cmd = self.command_input.clone();
                        self.execute_command(&cmd);
                        self.command_input.clear();
                    }
                    if cmd_resp.has_focus() {
                        ui.label(RichText::new(&self.command_hint).small().color(t.on_surface_variant));
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let mode_label = if self.settings.dark_mode { "Светлая тема" } else { "Тёмная тема" };
                        if material_button(ui, mode_label, &t, false).clicked() {
                            self.settings.dark_mode = !self.settings.dark_mode;
                            self.mark_settings_dirty();
                        }
                        if material_button(ui, "Настройки", &t, false).clicked() {
                            self.settings.show_sidebar = true;
                            self.sidebar_tab = SidebarTab::Settings;
                        }
                        if material_button(ui, "Аккаунт", &t, false).clicked() {
                            self.settings.show_sidebar = true;
                            self.sidebar_tab = SidebarTab::Account;
                        }
                    });
                });
            });

        // Status bar
        egui::TopBottomPanel::bottom("status_bar")
            .frame(
                egui::Frame::new()
                    .fill(t.surface_container)
                    .inner_margin(egui::Margin::symmetric(12, 6))
                    .stroke(Stroke::new(1.0_f32, t.outline_variant)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let dirty = self.active_tab().map(|t| t.dirty).unwrap_or(false);
                    let status_color = if dirty { t.warn } else { t.on_surface_variant };
                    ui.label(RichText::new(&self.status).color(status_color));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("CoreIDE 0.1.0").color(t.on_surface_variant));
                        if let Some(tab) = self.active_tab() {
                            ui.separator();
                            ui.label(RichText::new(format!("UTF-8")).color(t.on_surface_variant));
                            ui.separator();
                            ui.label(RichText::new(format!("Tab: {}", self.settings.tab_size)).color(t.on_surface_variant));
                            ui.separator();
                            ui.label(RichText::new(format!("Строк: {}", tab.line_count())).color(t.on_surface_variant));
                            ui.separator();
                            ui.label(RichText::new(format!("Ln {}, Col {}", tab.cursor_line, tab.cursor_col)).color(t.primary));
                            ui.separator();
                            ui.label(RichText::new(if tab.dirty { "● Изменён" } else { "✓ Сохранён" }).color(if tab.dirty { t.warn } else { t.ok }));
                            ui.separator();
                            ui.label(RichText::new(&tab.language).color(t.secondary));
                        }
                    });
                });
            });

        // Bottom panel
        if self.settings.show_bottom_panel {
            egui::TopBottomPanel::bottom("bottom_panel")
                .resizable(true)
                .default_height(190.0)
                .frame(
                    egui::Frame::new()
                        .fill(t.surface_container_low)
                        .inner_margin(10.0)
                        .stroke(Stroke::new(1.0_f32, t.outline_variant)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.bottom_tab, BottomTab::Terminal, "Терминал");
                        ui.selectable_value(&mut self.bottom_tab, BottomTab::Problems, "Проблемы");
                        ui.selectable_value(&mut self.bottom_tab, BottomTab::Output, "Вывод");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("✕").on_hover_text("Скрыть панель").clicked() {
                                self.settings.show_bottom_panel = false;
                                self.mark_settings_dirty();
                            }
                        });
                    });
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(4.0);
                    match self.bottom_tab {
                        BottomTab::Terminal => {
                            ui.label(RichText::new("Встроенный терминал (заглушка интерфейса).").color(t.on_surface_variant));
                            ui.add_space(4.0);
                            ui.monospace("PS> cargo check");
                            ui.monospace("    Проверка проекта выполняется из терминала системы/встроенного PTY в будущей версии.");
                        }
                        BottomTab::Problems => {
                            let dirty_count = self.tabs.iter().filter(|t| t.dirty).count();
                            if dirty_count == 0 {
                                ui.label(RichText::new("Проблем не обнаружено. Несохранённых файлов нет.").color(t.ok));
                            } else {
                                ui.label(RichText::new(format!("Несохранённых файлов: {dirty_count}")).color(t.warn));
                                for tab in &self.tabs {
                                    if tab.dirty {
                                        ui.label(format!("• {} — есть несохранённые изменения", tab.title));
                                    }
                                }
                            }
                        }
                        BottomTab::Output => {
                            ui.label(RichText::new("Вывод CoreIDE").strong().color(t.on_surface));
                            ui.monospace("CoreIDE запущен. Готово к редактированию.");
                            ui.monospace(format!(
                                "Тема: {} | Шрифт: {} | Автоопределение языка: {}",
                                if self.settings.dark_mode { "тёмная" } else { "светлая" },
                                self.settings.font_size as i32,
                                if self.settings.auto_detect_language { "вкл" } else { "выкл" }
                            ));
                            if let Some(tab) = self.active_tab() {
                                if let Some(path) = &tab.path {
                                    ui.monospace(format!("Активный файл: {}", path.display()));
                                } else {
                                    ui.monospace("Активный файл: (не сохранён)");
                                }
                            }
                        }
                    }
                });
        }

        // Sidebar
        if self.settings.show_sidebar {
            egui::SidePanel::left("sidebar")
                .resizable(true)
                .default_width(300.0)
                .frame(
                    egui::Frame::new()
                        .fill(t.surface)
                        .inner_margin(10.0)
                        .stroke(Stroke::new(1.0_f32, t.outline_variant)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.sidebar_tab, SidebarTab::Explorer, "Проводник");
                        ui.selectable_value(&mut self.sidebar_tab, SidebarTab::Settings, "Настройки");
                        ui.selectable_value(&mut self.sidebar_tab, SidebarTab::Account, "Аккаунт");
                    });
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(8.0);

                    match self.sidebar_tab {
                        SidebarTab::Explorer => {
                            self.draw_explorer(ui, &t.clone());
                        }
                        SidebarTab::Settings => {
                            self.draw_settings(ui, &t.clone());
                        }
                        SidebarTab::Account => {
                            self.draw_account(ui, &t.clone());
                        }
                    }
                });
        }

        // Central editor
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(t.background).inner_margin(10.0))
            .show(ctx, |ui| {
                self.draw_tabs(ui, &t);

                ui.add_space(8.0);

                let tclone = t.clone();
                let font_size = self.settings.font_size;
                let line_numbers = self.settings.line_numbers;
                let word_wrap = self.settings.word_wrap;
                let dark = self.settings.dark_mode;
                let tab_size = self.settings.tab_size;
                let syntax_set = &self.syntax_set;
                let theme_set = &self.theme_set;
                let active = self.active_tab;

                let Some(tab) = self.tabs.get_mut(active) else { return; };

                // Editor header
                ui.horizontal_wrapped(|ui| {
                    let path_text = if let Some(p) = &tab.path {
                        p.display().to_string()
                    } else {
                        "(не сохранён)".to_string()
                    };
                    ui.label(RichText::new(path_text).small().color(tclone.on_surface_variant));

                    ui.separator();
                    ui.label(RichText::new("Язык:").small().color(tclone.on_surface_variant));
                    egui::ComboBox::from_id_salt("language_selector")
                        .selected_text(tab.language.clone())
                        .show_ui(ui, |ui| {
                            for lang in language_options() {
                                ui.selectable_value(&mut tab.language, (*lang).to_string(), *lang);
                            }
                        });

                    if ui.small_button("Авто").on_hover_text("Определить язык по имени файла/содержимому").clicked() {
                        let detected = if let Some(p) = &tab.path {
                            detect_language(p, &tab.content)
                        } else {
                            detect_language_from_content(&tab.content)
                        };
                        tab.language = detected;
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("Tab = {} пробелов", tab_size)).small().color(tclone.on_surface_variant));
                    });
                });

                ui.add_space(6.0);

                let editor_frame = egui::Frame::new()
                    .fill(tclone.surface_container_low)
                    .stroke(Stroke::new(1.0_f32, tclone.glass_border))
                    .corner_radius(egui::CornerRadius::same(16))
                    .inner_margin(egui::Margin::symmetric(10, 10));

                editor_frame.show(ui, |ui| {
                    egui::ScrollArea::both().auto_shrink([false; 2]).show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            if line_numbers {
                                let line_count = tab.content.lines().count().max(1);
                                let mut nums = String::new();
                                for i in 1..=line_count {
                                    nums.push_str(&format!("{i}\n"));
                                }
                                ui.add(
                                    egui::TextEdit::multiline(&mut nums)
                                        .font(FontId::monospace(font_size))
                                        .desired_width(46.0)
                                        .interactive(false)
                                        .frame(false)
                                        .text_color(tclone.on_surface_variant),
                                );
                                ui.add_space(4.0);
                                let sep_rect = ui.available_rect_before_wrap();
                                let _ = sep_rect;
                                ui.separator();
                                ui.add_space(4.0);
                            }

                            let mut layouter = |ui: &egui::Ui, text: &str, wrap_width: f32| {
                                let mut job = highlight_code(ui, syntax_set, theme_set, text, &tab.language, font_size, dark);
                                if word_wrap {
                                    job.wrap.max_width = wrap_width;
                                } else {
                                    job.wrap.max_width = f32::INFINITY;
                                }
                                ui.fonts(|f| f.layout_job(job))
                            };

                            let prev = tab.content.clone();
                            let output = egui::TextEdit::multiline(&mut tab.content)
                                .font(FontId::monospace(font_size))
                                .code_editor()
                                .desired_width(f32::INFINITY)
                                .desired_rows(30)
                                .lock_focus(true)
                                .frame(false)
                                .layouter(&mut layouter)
                                .show(ui);

                            if output.response.changed() && tab.content != prev {
                                tab.dirty = true;
                                if self.settings.auto_detect_language && tab.path.is_none() {
                                    // light autodetect for untitled files by content
                                    let detected = detect_language_from_content(&tab.content);
                                    if detected != "Plain Text" {
                                        tab.language = detected;
                                    }
                                }
                            }

                            // Tab key -> spaces (simple)
                            if output.response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Tab)) {
                                // Best-effort: append spaces at end is bad; instead ignore here.
                                // egui TextEdit consumes tab for focus by default in some configs; we keep simple.
                            }

                            if let Some(cursor_range) = output.cursor_range {
                                let char_index = cursor_range.primary.ccursor.index;
                                let (line, col) = cursor_line_col(&tab.content, char_index);
                                tab.cursor_line = line;
                                tab.cursor_col = col;
                            }
                        });
                    });
                });
            });

        // Periodic settings save
        self.persist_settings(false);
    }
}

impl CoreIdeApp {
    fn draw_tabs(&mut self, ui: &mut egui::Ui, t: &theme::MaterialTheme) {
        ui.horizontal_wrapped(|ui| {
            let mut to_close: Option<usize> = None;
            let mut to_activate: Option<usize> = None;
            for i in 0..self.tabs.len() {
                let active = i == self.active_tab;
                let (title, dirty, lang) = {
                    let tab = &self.tabs[i];
                    (tab.title.clone(), tab.dirty, tab.language.clone())
                };
                let label = if dirty { format!("● {title}") } else { title.clone() };

                let frame = egui::Frame::new()
                    .fill(if active { t.primary_container } else { t.surface_container_high })
                    .stroke(Stroke::new(
                        1.0_f32,
                        if active { t.primary } else { t.outline_variant },
                    ))
                    .corner_radius(egui::CornerRadius::same(14))
                    .inner_margin(egui::Margin::symmetric(10, 6));

                frame.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let text_color = if active { t.on_primary_container } else { t.on_surface };
                        let btn = egui::Button::new(RichText::new(label).color(text_color))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE)
                            .corner_radius(egui::CornerRadius::same(10));
                        let resp = ui.add(btn).on_hover_text(format!("{title} • {lang}"));
                        if resp.clicked() {
                            to_activate = Some(i);
                        }
                        let close = egui::Button::new(RichText::new("✕").size(12.0).color(t.on_surface_variant))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE)
                            .corner_radius(egui::CornerRadius::same(8));
                        if ui.add(close).on_hover_text("Закрыть вкладку").clicked() {
                            to_close = Some(i);
                        }
                    });
                });
                ui.add_space(4.0);
            }

            if let Some(i) = to_activate {
                self.active_tab = i;
            }
            if let Some(i) = to_close {
                self.close_tab(i);
            }
        });
    }

    fn draw_explorer(&mut self, ui: &mut egui::Ui, t: &theme::MaterialTheme) {
        ui.label(RichText::new("Проводник").strong().color(t.on_surface));
        ui.label(RichText::new("Текущая папка проекта").small().color(t.on_surface_variant));
        ui.add_space(6.0);

        let mut open_path: Option<PathBuf> = None;
        let mut entries: Vec<_> = std::fs::read_dir(".")
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .collect();
        entries.sort_by_key(|e| {
            let p = e.path();
            (!p.is_dir(), e.file_name().to_string_lossy().to_lowercase())
        });

        egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
            for entry in entries.into_iter().take(120) {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with(".git") || name == "target" {
                    continue;
                }
                let is_dir = path.is_dir();
                let label = if is_dir { format!("▸ {name}") } else { format!("  {name}") };
                let response = ui.selectable_label(false, label);
                if response.clicked() && !is_dir {
                    open_path = Some(path);
                }
            }
        });

        if let Some(path) = open_path {
            self.open_path(path);
        }

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(8.0);
        ui.label(RichText::new("Недавние файлы").strong().color(t.on_surface));
        let recent = self.settings.recent_files.clone();
        if recent.is_empty() {
            ui.label(RichText::new("Пока пусто").small().color(t.on_surface_variant));
        } else {
            for p in recent.iter().take(8) {
                let pb = PathBuf::from(p);
                let name = pb
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or(p.as_str());
                if ui.small_button(name).on_hover_text(p).clicked() {
                    if pb.exists() {
                        self.open_path(pb);
                    } else {
                        self.status = format!("Файл не найден: {p}");
                    }
                }
            }
        }
    }

    fn draw_settings(&mut self, ui: &mut egui::Ui, t: &theme::MaterialTheme) {
        ui.label(RichText::new("Настройки (Material You)").strong().color(t.on_surface));
        ui.add_space(6.0);
        ui.label(RichText::new("Seed-цвет темы").color(t.on_surface_variant));
        let mut rgb = self.settings.seed_color;
        if ui.color_edit_button_srgb(&mut rgb).changed() {
            self.settings.seed_color = rgb;
            self.mark_settings_dirty();
        }

        ui.add_space(8.0);
        let mut changed = false;
        changed |= ui.checkbox(&mut self.settings.dark_mode, "Тёмная тема").changed();
        changed |= ui.checkbox(&mut self.settings.line_numbers, "Номера строк").changed();
        changed |= ui.checkbox(&mut self.settings.word_wrap, "Перенос строк").changed();
        changed |= ui.checkbox(&mut self.settings.show_sidebar, "Показывать боковую панель").changed();
        changed |= ui.checkbox(&mut self.settings.show_bottom_panel, "Показывать нижнюю панель").changed();
        changed |= ui
            .checkbox(&mut self.settings.auto_detect_language, "Автоопределение языка при открытии/вводе")
            .changed();

        ui.add_space(8.0);
        ui.label("Размер шрифта");
        changed |= ui
            .add(egui::Slider::new(&mut self.settings.font_size, 10.0..=28.0).step_by(1.0))
            .changed();
        ui.label("Размер табуляции (визуальная настройка)");
        changed |= ui.add(egui::Slider::new(&mut self.settings.tab_size, 2..=8)).changed();

        if changed {
            self.mark_settings_dirty();
        }

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if material_button(ui, "Сохранить настройки", t, true).clicked() {
                self.persist_settings(true);
            }
            if material_button(ui, "Сбросить", t, false).clicked() {
                let account = self.settings.account.clone();
                let recent = self.settings.recent_files.clone();
                self.settings = Settings::default();
                self.settings.account = account;
                self.settings.recent_files = recent;
                self.mark_settings_dirty();
                self.status = "Настройки сброшены (аккаунт и недавние файлы сохранены)".into();
            }
        });

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(8.0);
        ui.label(RichText::new("Путь файла настроек").small().color(t.on_surface_variant));
        ui.label(RichText::new(settings_path().display().to_string()).small().monospace().color(t.primary));
        ui.add_space(6.0);
        ui.label(
            RichText::new("Настройки сохраняются автоматически и в JSON. Тема использует Material You seed-цвет.")
                .small()
                .color(t.on_surface_variant),
        );
    }

    fn draw_account(&mut self, ui: &mut egui::Ui, t: &theme::MaterialTheme) {
        ui.label(RichText::new("Аккаунт (заглушка)").strong().color(t.on_surface));
        ui.label(
            RichText::new("Локальный UI для будущей синхронизации и профиля.")
                .small()
                .color(t.on_surface_variant),
        );
        ui.add_space(10.0);

        egui::Frame::new()
            .fill(t.surface_container_high)
            .stroke(Stroke::new(1.0_f32, t.glass_border))
            .corner_radius(egui::CornerRadius::same(16))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                let status_text = if self.settings.account.signed_in {
                    "Вход выполнен"
                } else {
                    "Гость (не выполнен вход)"
                };
                ui.label(RichText::new(status_text).color(if self.settings.account.signed_in { t.ok } else { t.warn }));
                ui.add_space(8.0);

                ui.label("Email");
                let email_resp = ui.add(
                    egui::TextEdit::singleline(&mut self.settings.account.email)
                        .hint_text("you@example.com")
                        .desired_width(f32::INFINITY),
                );
                if email_resp.changed() {
                    self.mark_settings_dirty();
                }

                ui.add_space(6.0);
                ui.label("Имя профиля");
                let name_resp = ui.add(
                    egui::TextEdit::singleline(&mut self.settings.account.display_name)
                        .hint_text("Имя пользователя")
                        .desired_width(f32::INFINITY),
                );
                if name_resp.changed() {
                    self.mark_settings_dirty();
                }

                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    if !self.settings.account.signed_in {
                        if material_button(ui, "Войти", t, true).clicked() {
                            let email = self.settings.account.email.trim().to_string();
                            if email.is_empty() || !email.contains('@') {
                                self.settings.account.status = "Введите корректный email для входа".into();
                                self.status = "Не удалось войти: некорректный email".into();
                            } else {
                                self.settings.account.signed_in = true;
                                if self.settings.account.display_name.trim().is_empty() {
                                    let name = email.split('@').next().unwrap_or("Пользователь").to_string();
                                    self.settings.account.display_name = name;
                                }
                                self.settings.account.status = "Вход выполнен (локально)".into();
                                self.status = "Аккаунт: вход выполнен (локальная заглушка)".into();
                                self.mark_settings_dirty();
                            }
                        }
                    } else {
                        if material_button(ui, "Выйти", t, false).clicked() {
                            self.settings.account.signed_in = false;
                            self.settings.account.status = "Вы вышли из аккаунта (локально)".into();
                            self.status = "Аккаунт: выполнен выход".into();
                            self.mark_settings_dirty();
                        }
                    }

                    if material_button(ui, "Синхронизировать", t, false).clicked() {
                        self.sync_account_stub();
                    }
                });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(6.0);
                ui.label(RichText::new("Статус").small().color(t.on_surface_variant));
                ui.label(
                    RichText::new(if self.settings.account.status.is_empty() {
                        "Нет действий".to_string()
                    } else {
                        self.settings.account.status.clone()
                    })
                    .color(t.on_surface),
                );
                ui.add_space(4.0);
                ui.label(RichText::new("Последняя синхронизация").small().color(t.on_surface_variant));
                ui.label(
                    RichText::new(if self.settings.account.last_sync.is_empty() {
                        "ещё не выполнялась".to_string()
                    } else {
                        self.settings.account.last_sync.clone()
                    })
                    .color(t.on_surface),
                );
            });

        ui.add_space(10.0);
        ui.label(
            RichText::new("Примечание: это локальная заглушка без сетевой авторизации. Готово для подключения реального backend позже.")
                .small()
                .color(t.on_surface_variant),
        );
    }
}

fn apply_material_style(ctx: &egui::Context, t: &theme::MaterialTheme, font_size: f32) {
    let mut style = (*ctx.style()).clone();
    style.visuals.dark_mode = t.dark;
    style.visuals.override_text_color = Some(t.on_surface);
    style.visuals.panel_fill = t.surface;
    style.visuals.window_fill = t.glass;
    style.visuals.extreme_bg_color = t.surface_container_low;
    style.visuals.faint_bg_color = t.surface_container;
    style.visuals.code_bg_color = t.surface_container_low;
    style.visuals.selection.bg_fill = t.primary_container;
    style.visuals.selection.stroke = Stroke::new(1.0_f32, t.primary);
    style.visuals.hyperlink_color = t.primary;

    style.visuals.widgets.noninteractive.bg_fill = t.surface;
    style.visuals.widgets.noninteractive.weak_bg_fill = t.surface;
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, t.on_surface);
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, t.outline_variant);
    style.visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(12);

    style.visuals.widgets.inactive.bg_fill = t.surface_container_high;
    style.visuals.widgets.inactive.weak_bg_fill = t.surface_container_high;
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, t.on_surface);
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, t.outline_variant);
    style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(12);

    style.visuals.widgets.hovered.bg_fill = t.secondary_container;
    style.visuals.widgets.hovered.weak_bg_fill = t.secondary_container;
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, t.on_secondary_container);
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, t.primary);
    style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(12);

    style.visuals.widgets.active.bg_fill = t.primary_container;
    style.visuals.widgets.active.weak_bg_fill = t.primary_container;
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, t.on_primary_container);
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, t.primary);
    style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(12);

    style.visuals.widgets.open.bg_fill = t.surface_container_high;
    style.visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, t.on_surface);
    style.visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, t.outline_variant);

    style.spacing.item_spacing = Vec2::new(8.0, 7.0);
    style.spacing.button_padding = Vec2::new(12.0, 7.0);
    style.spacing.interact_size = Vec2::new(28.0, 28.0);
    style.spacing.indent = 16.0;

    style.text_styles.insert(egui::TextStyle::Body, FontId::proportional(font_size));
    style.text_styles.insert(egui::TextStyle::Button, FontId::proportional(font_size));
    style.text_styles.insert(egui::TextStyle::Small, FontId::proportional((font_size - 2.0).max(10.0)));
    style.text_styles.insert(egui::TextStyle::Monospace, FontId::monospace(font_size));
    style.text_styles.insert(egui::TextStyle::Heading, FontId::proportional(font_size + 5.0));

    ctx.set_style(style);
}

fn material_button(ui: &mut egui::Ui, text: &str, t: &theme::MaterialTheme, primary: bool) -> egui::Response {
    let (fill, fg, stroke) = if primary {
        (t.primary_container, t.on_primary_container, t.primary)
    } else {
        (t.secondary_container, t.on_secondary_container, t.outline_variant)
    };
    let btn = egui::Button::new(RichText::new(text).color(fg))
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, stroke))
        .corner_radius(egui::CornerRadius::same(18));
    ui.add(btn)
}

fn detect_language(path: &Path, content: &str) -> String {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "rs" => "Rust".into(),
        "toml" => "TOML".into(),
        "json" => "JSON".into(),
        "md" | "markdown" => "Markdown".into(),
        "js" => "JavaScript".into(),
        "ts" => "TypeScript".into(),
        "tsx" => "TypeScript".into(),
        "jsx" => "JavaScript".into(),
        "py" => "Python".into(),
        "html" | "htm" => "HTML".into(),
        "css" => "CSS".into(),
        "scss" => "SCSS".into(),
        "yml" | "yaml" => "YAML".into(),
        "xml" | "svg" => "XML".into(),
        "sql" => "SQL".into(),
        "sh" | "ps1" | "bat" => "Bash".into(),
        "c" | "h" => "C".into(),
        "cpp" | "cc" | "cxx" | "hpp" => "C++".into(),
        "java" => "Java".into(),
        "go" => "Go".into(),
        "lua" => "Lua".into(),
        _ => detect_language_from_content(content),
    }
}

fn detect_language_from_content(content: &str) -> String {
    let trimmed = content.trim_start();
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        return "JSON".into();
    }
    if trimmed.starts_with("# ") || trimmed.contains("\n## ") {
        return "Markdown".into();
    }
    if trimmed.contains("fn main()") || trimmed.contains("pub struct ") || trimmed.contains("use std::") {
        return "Rust".into();
    }
    if trimmed.contains("<html") || trimmed.contains("<!DOCTYPE html") {
        return "HTML".into();
    }
    if trimmed.contains("def ") && trimmed.contains(":") {
        return "Python".into();
    }
    "Plain Text".into()
}

fn language_options() -> &'static [&'static str] {
    &[
        "Plain Text",
        "Rust",
        "TOML",
        "JSON",
        "Markdown",
        "JavaScript",
        "TypeScript",
        "Python",
        "HTML",
        "CSS",
        "YAML",
        "XML",
        "SQL",
        "Bash",
        "C",
        "C++",
        "Java",
        "Go",
        "Lua",
    ]
}

fn highlight_code(
    ui: &egui::Ui,
    syntax_set: &SyntaxSet,
    theme_set: &ThemeSet,
    text: &str,
    language: &str,
    font_size: f32,
    dark: bool,
) -> egui::text::LayoutJob {
    let syntax = syntax_set
        .find_syntax_by_name(language)
        .or_else(|| syntax_set.find_syntax_by_extension(&language.to_lowercase()))
        .or_else(|| syntax_set.find_syntax_by_token(&language.to_lowercase()))
        .unwrap_or_else(|| syntax_set.find_syntax_plain_text());

    let theme_name = pick_syntect_theme(theme_set, dark);
    let theme = theme_set
        .themes
        .get(theme_name)
        .or_else(|| theme_set.themes.values().next())
        .unwrap();

    let mut h = HighlightLines::new(syntax, theme);
    let mut job = egui::text::LayoutJob::default();

    for line in LinesWithEndings::from(text) {
        let ranges = h.highlight_line(line, syntax_set).unwrap_or_default();
        for (style, part) in ranges {
            let fg = style.foreground;
            let color = Color32::from_rgb(fg.r, fg.g, fg.b);
            let mut fmt = egui::TextFormat::default();
            fmt.font_id = FontId::monospace(font_size);
            fmt.color = color;
            if style.font_style.contains(FontStyle::ITALIC) {
                fmt.italics = true;
            }
            if style.font_style.contains(FontStyle::UNDERLINE) {
                fmt.underline = Stroke::new(1.0_f32, color);
            }
            if style.font_style.contains(FontStyle::BOLD) {
                // egui doesn't have bold font toggle in TextFormat directly; keep color/style emphasis.
            }
            job.append(part, 0.0, fmt);
        }
    }

    if text.is_empty() {
        job.append(
            "",
            0.0,
            egui::TextFormat {
                font_id: FontId::monospace(font_size),
                color: ui.visuals().text_color(),
                ..Default::default()
            },
        );
    }

    job
}

fn pick_syntect_theme(theme_set: &ThemeSet, dark: bool) -> &'static str {
    // Prefer themes that exist in default syntect theme set.
    if dark {
        if theme_set.themes.contains_key("base16-ocean.dark") {
            "base16-ocean.dark"
        } else if theme_set.themes.contains_key("base16-eighties.dark") {
            "base16-eighties.dark"
        } else if theme_set.themes.contains_key("base16-mocha.dark") {
            "base16-mocha.dark"
        } else {
            // fallback to any key name at runtime handled by caller
            "base16-ocean.dark"
        }
    } else if theme_set.themes.contains_key("InspiredGitHub") {
        "InspiredGitHub"
    } else if theme_set.themes.contains_key("Solarized (light)") {
        "Solarized (light)"
    } else {
        "InspiredGitHub"
    }
}

fn cursor_line_col(text: &str, char_index: usize) -> (usize, usize) {
    let mut line = 1usize;
    let mut col = 1usize;
    for (i, ch) in text.chars().enumerate() {
        if i >= char_index {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    // if cursor is exactly at end
    let total_chars = text.chars().count();
    if char_index >= total_chars && total_chars > 0 {
        // already computed by iterating up to end; but loop stopped when i >= char_index
        // recompute safely for end-of-text
        let mut l = 1usize;
        let mut c = 1usize;
        let mut count = 0usize;
        for ch in text.chars() {
            if count >= char_index {
                break;
            }
            if ch == '\n' {
                l += 1;
                c = 1;
            } else {
                c += 1;
            }
            count += 1;
        }
        return (l, c);
    }
    (line, col)
}

fn settings_path() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        PathBuf::from(appdata).join("CoreIDE").join("settings.json")
    } else if let Ok(home) = std::env::var("USERPROFILE") {
        PathBuf::from(home).join(".coreide").join("settings.json")
    } else {
        PathBuf::from("coreide_settings.json")
    }
}

fn load_settings() -> (Settings, String) {
    let path = settings_path();
    if !path.exists() {
        return (
            Settings::default(),
            format!("Готово. Настройки будут сохранены в {}", path.display()),
        );
    }
    match fs::read_to_string(&path) {
        Ok(content) => match serde_json::from_str::<Settings>(&content) {
            Ok(settings) => (settings, format!("Настройки загружены: {}", path.display())),
            Err(e) => (
                Settings::default(),
                format!("Ошибка чтения settings.json, использованы настройки по умолчанию: {e}"),
            ),
        },
        Err(e) => (
            Settings::default(),
            format!("Не удалось прочитать settings.json, использованы настройки по умолчанию: {e}"),
        ),
    }
}

fn save_settings(settings: &Settings) -> Result<PathBuf, String> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("не удалось создать папку {}: {e}", parent.display()))?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|e| format!("ошибка сериализации: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("не удалось записать {}: {e}", path.display()))?;
    Ok(path)
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn now_human_timestamp() -> String {
    // Simple local-less timestamp without extra crates: UNIX seconds.
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("unix:{secs}")
}
