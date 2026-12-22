mod theme;

use eframe::egui;
use egui::{Color32, FontId, RichText, Stroke, Vec2};
use rfd::FileDialog;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

const MAX_HIGHLIGHT_BYTES: usize = 200_000;
const MAX_HIGHLIGHT_LINES: usize = 4_000;
const EXPLORER_REFRESH_SECS: u64 = 5;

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
    revision: u64,
    highlight: HighlightCache,
    line_cache: LineNumberCache,
}

#[derive(Debug, Clone, Default)]
struct HighlightCache {
    revision: u64,
    language: String,
    dark_mode: bool,
    font_size_bits: u32,
    text_len: usize,
    plain: bool,
    job: egui::text::LayoutJob,
    ready: bool,
}

#[derive(Debug, Clone, Default)]
struct LineNumberCache {
    line_count: usize,
    font_size_bits: u32,
    text: String,
}

#[derive(Debug, Clone)]
struct FileEntry {
    name: String,
    path: PathBuf,
    is_dir: bool,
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
            revision: 1,
            highlight: HighlightCache::default(),
            line_cache: LineNumberCache::default(),
        })
    }

    fn untitled(index: usize) -> Self {
        Self {
            title: format!("untitled-{index}.rs"),
            path: None,
            content: String::from(
                "// Welcome to CoreIDE\nfn main() {\n    println!(\"Hello from CoreIDE!\");\n}\n",
            ),
            dirty: false,
            language: "Rust".to_string(),
            cursor_line: 1,
            cursor_col: 1,
            revision: 1,
            highlight: HighlightCache::default(),
            line_cache: LineNumberCache::default(),
        }
    }

    fn line_count(&self) -> usize {
        self.content.lines().count().max(1)
    }

    fn bump_revision(&mut self) {
        self.revision = self.revision.wrapping_add(1);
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
    explorer_entries: Vec<FileEntry>,
    explorer_last_refresh: Option<Instant>,
    explorer_dir: PathBuf,
    cached_theme: theme::MaterialTheme,
    cached_theme_seed: [u8; 3],
    cached_theme_dark: bool,
}

impl CoreIdeApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let syntax_set = SyntaxSet::load_defaults_newlines();
        let theme_set = ThemeSet::load_defaults();
        let (settings, settings_msg) = load_settings();
        let cached_theme = theme::MaterialTheme::from_seed(settings.seed_color, settings.dark_mode);
        let mut app = Self {
            cached_theme_seed: settings.seed_color,
            cached_theme_dark: settings.dark_mode,
            cached_theme,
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
            command_hint: String::from("Commands: help, open, save, new, settings, account, theme dark/light, font +/-, wrap, sidebar, panel, sync"),
            settings_dirty: false,
            last_settings_save_ms: now_ms(),
            explorer_entries: Vec::new(),
            explorer_last_refresh: None,
            explorer_dir: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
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
        self.cached_theme.clone()
    }

    fn refresh_theme(&mut self) {
        if self.cached_theme_seed != self.settings.seed_color || self.cached_theme_dark != self.settings.dark_mode {
            self.cached_theme = theme::MaterialTheme::from_seed(self.settings.seed_color, self.settings.dark_mode);
            self.cached_theme_seed = self.settings.seed_color;
            self.cached_theme_dark = self.settings.dark_mode;
        }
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
                    self.status = format!("Saved: {}", path.display());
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
            self.status = format!("Already open: {}", path.display());
            return;
        }
        match EditorTab::from_path(path.clone()) {
            Ok(tab) => {
                self.status = format!("Opened: {}", path.display());
                self.push_recent_file(&path);
                self.tabs.push(tab);
                self.active_tab = self.tabs.len() - 1;
            }
            Err(e) => self.status = format!("Save error: {e}"),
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
        self.status = "New tab created.".to_string();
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
                self.status = "Commands: open/save/new/settings/account/theme dark|light/font +/-/wrap/sidebar/panel/sync".into();
                self.command_hint = "Examples: theme light, font +, open, sync".into();
            }
            "settings" => {
                self.sidebar_tab = SidebarTab::Settings;
                self.settings.show_sidebar = true;
                self.status = "Settings opened.".into();
            }
            "account" => {
                self.sidebar_tab = SidebarTab::Account;
                self.settings.show_sidebar = true;
                self.status = "Account opened.".into();
            }
            "new" => self.new_tab(),
            "open" => self.open_file_dialog(),
            "save" => self.save_active(),
            "theme dark" | "dark" => {
                self.settings.dark_mode = true;
                self.refresh_theme();
                self.mark_settings_dirty();
                self.status = "Theme: dark.".into();
            }
            "theme light" | "light" => {
                self.settings.dark_mode = false;
                self.refresh_theme();
                self.mark_settings_dirty();
                self.status = "Theme: light.".into();
            }
            "font +" | "font+" => {
                self.settings.font_size = (self.settings.font_size + 1.0).min(28.0);
                self.mark_settings_dirty();
                self.status = format!("Font size: {}", self.settings.font_size as i32);
            }
            "font -" | "font-" => {
                self.settings.font_size = (self.settings.font_size - 1.0).max(10.0);
                self.mark_settings_dirty();
                self.status = format!("Font size: {}", self.settings.font_size as i32);
            }
            "wrap" => {
                self.settings.word_wrap = !self.settings.word_wrap;
                self.mark_settings_dirty();
                self.status = format!("Word wrap: {}", if self.settings.word_wrap { "on" } else { "off" });
            }
            "sidebar" => {
                self.settings.show_sidebar = !self.settings.show_sidebar;
                self.mark_settings_dirty();
                self.status = format!("Sidebar: {}", if self.settings.show_sidebar { "on" } else { "off" });
            }
            "panel" => {
                self.settings.show_bottom_panel = !self.settings.show_bottom_panel;
                self.mark_settings_dirty();
                self.status = format!("Bottom panel: {}", if self.settings.show_bottom_panel { "on" } else { "off" });
            }
            "sync" => {
                self.sync_account_stub();
            }
            _ => {
                self.status = format!("Unknown command: {cmd}");
                self.command_hint = "Type 'help' for commands.".into();
            }
        }
    }

    fn sync_account_stub(&mut self) {
        if !self.settings.account.signed_in {
            self.settings.account.status = "Not signed in.".to_string();
            self.status = "Sync unavailable: sign in first.".into();
            return;
        }
        self.settings.account.last_sync = now_human_timestamp();
        self.settings.account.status = "Synced (local placeholder).".to_string();
        self.mark_settings_dirty();
        self.status = "Sync completed (local placeholder).".into();
    }
}

impl eframe::App for CoreIdeApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.persist_settings(true);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.refresh_theme();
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
                    .fill(t.surface_container_low)
                    .inner_margin(egui::Margin::symmetric(14, 10))
                    .stroke(Stroke::new(1.0_f32, t.outline_variant)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("CoreIDE").size(22.0).strong().color(t.primary));
                    ui.label(RichText::new("material").small().color(t.on_surface_variant));
                    ui.add_space(12.0);

                    if material_button(ui, "New", &t, true).clicked() {
                        self.new_tab();
                    }
                    if material_button(ui, "Open", &t, false).clicked() {
                        self.open_file_dialog();
                    }
                    if material_button(ui, "Save", &t, false).clicked() {
                        self.save_active();
                    }

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(10.0);
                    ui.label(RichText::new("Command").small().color(t.on_surface_variant));
                    let cmd_resp = ui.add(
                        egui::TextEdit::singleline(&mut self.command_input)
                            .desired_width(260.0)
                            .hint_text("help / open / theme dark / font +"),
                    );
                    let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if cmd_resp.lost_focus() && enter_pressed {
                        let cmd = self.command_input.clone();
                        self.execute_command(&cmd);
                        self.command_input.clear();
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let mode_label = if self.settings.dark_mode { "Dark" } else { "Light" };
                        if material_button(ui, mode_label, &t, false).clicked() {
                            self.settings.dark_mode = !self.settings.dark_mode;
                            self.mark_settings_dirty();
                        }
                        if material_button(ui, "Settings", &t, false).clicked() {
                            self.settings.show_sidebar = true;
                            self.sidebar_tab = SidebarTab::Settings;
                        }
                        if material_button(ui, "Account", &t, false).clicked() {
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
                    .inner_margin(egui::Margin::symmetric(14, 6))
                    .stroke(Stroke::new(1.0_f32, t.outline_variant)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let dirty = self.active_tab().map(|tab| tab.dirty).unwrap_or(false);
                    let status_color = if dirty { t.warn } else { t.on_surface_variant };
                    ui.label(RichText::new(&self.status).color(status_color).small());

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("CoreIDE 0.1.0").small().color(t.on_surface_variant));
                        if let Some(tab) = self.active_tab() {
                            ui.separator();
                            ui.label(RichText::new("UTF-8").small().color(t.on_surface_variant));
                            ui.separator();
                            ui.label(RichText::new(format!("Tab: {}", self.settings.tab_size)).small().color(t.on_surface_variant));
                            ui.separator();
                            ui.label(RichText::new(format!("Lines: {}", tab.line_count())).small().color(t.on_surface_variant));
                            ui.separator();
                            ui.label(RichText::new(format!("Ln {}, Col {}", tab.cursor_line, tab.cursor_col)).small().color(t.primary));
                            ui.separator();
                            ui.label(RichText::new(if tab.dirty { "Unsaved" } else { "Saved" }).small().color(if tab.dirty { t.warn } else { t.ok }));
                            ui.separator();
                            ui.label(RichText::new(&tab.language).small().color(t.secondary));
                        }
                    });
                });
            });

        // Bottom panel
        if self.settings.show_bottom_panel {
            egui::TopBottomPanel::bottom("bottom_panel")
                .resizable(true)
                .default_height(180.0)
                .frame(
                    egui::Frame::new()
                        .fill(t.surface_container_low)
                        .inner_margin(10.0)
                        .stroke(Stroke::new(1.0_f32, t.outline_variant)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.bottom_tab, BottomTab::Terminal, "Terminal");
                        ui.selectable_value(&mut self.bottom_tab, BottomTab::Problems, "Problems");
                        ui.selectable_value(&mut self.bottom_tab, BottomTab::Output, "Output");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Hide").on_hover_text("Hide panel").clicked() {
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
                            ui.label(RichText::new("Built-in terminal (placeholder).").color(t.on_surface_variant));
                            ui.add_space(4.0);
                            ui.monospace("PS> cargo check");
                            ui.monospace("    (real PTY terminal can be added later)");
                        }
                        BottomTab::Problems => {
                            let dirty_count = self.tabs.iter().filter(|t| t.dirty).count();
                            if dirty_count == 0 {
                                ui.label(RichText::new("No issues detected.").color(t.ok));
                            } else {
                                ui.label(RichText::new(format!("Unsaved files: {dirty_count}")).color(t.warn));
                                for tab in &self.tabs {
                                    if tab.dirty {
                                        ui.label(format!("- {} (unsaved changes)", tab.title));
                                    }
                                }
                            }
                        }
                        BottomTab::Output => {
                            ui.label(RichText::new("CoreIDE Output").strong().color(t.on_surface));
                            ui.monospace(format!(
                                "Theme: {} | Font: {} | Auto language: {}",
                                if self.settings.dark_mode { "dark" } else { "light" },
                                self.settings.font_size as i32,
                                if self.settings.auto_detect_language { "on" } else { "off" }
                            ));
                            if let Some(tab) = self.active_tab() {
                                if let Some(path) = &tab.path {
                                    ui.monospace(format!("Active file: {}", path.display()));
                                } else {
                                    ui.monospace("Active file: (not saved)");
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
                .default_width(290.0)
                .frame(
                    egui::Frame::new()
                        .fill(t.surface)
                        .inner_margin(12.0)
                        .stroke(Stroke::new(1.0_f32, t.outline_variant)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.sidebar_tab, SidebarTab::Explorer, "Explorer");
                        ui.selectable_value(&mut self.sidebar_tab, SidebarTab::Settings, "Settings");
                        ui.selectable_value(&mut self.sidebar_tab, SidebarTab::Account, "Account");
                    });
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);

                    match self.sidebar_tab {
                        SidebarTab::Explorer => {
                            self.draw_explorer(ui, &t);
                        }
                        SidebarTab::Settings => {
                            self.draw_settings(ui, &t);
                        }
                        SidebarTab::Account => {
                            self.draw_account(ui, &t);
                        }
                    }
                });
        }

        // Central editor
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(t.background).inner_margin(12.0))
            .show(ctx, |ui| {
                self.draw_tabs(ui, &t);

                ui.add_space(10.0);

                let tclone = t;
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
                egui::Frame::new()
                    .fill(tclone.surface_container)
                    .stroke(Stroke::new(1.0_f32, tclone.outline_variant))
                    .corner_radius(egui::CornerRadius::same(12))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            let path_text = if let Some(p) = &tab.path {
                                p.display().to_string()
                            } else {
                                "(unsaved)".to_string()
                            };
                            ui.label(RichText::new(path_text).small().color(tclone.on_surface_variant));
                            ui.separator();
                            ui.label(RichText::new("Language").small().color(tclone.on_surface_variant));
                            egui::ComboBox::from_id_salt("language_selector")
                                .selected_text(tab.language.as_str())
                                .show_ui(ui, |ui| {
                                    for lang in language_options() {
                                        ui.selectable_value(&mut tab.language, (*lang).to_string(), *lang);
                                    }
                                });
                            if ui.small_button("Auto").on_hover_text("Detect language from file/content").clicked() {
                                let detected = if let Some(p) = &tab.path {
                                    detect_language(p, &tab.content)
                                } else {
                                    detect_language_from_content(&tab.content)
                                };
                                tab.language = detected;
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new(format!("Spaces: {tab_size}")).small().color(tclone.on_surface_variant));
                            });
                        });
                    });

                ui.add_space(8.0);

                let editor_frame = egui::Frame::new()
                    .fill(tclone.surface_container_low)
                    .stroke(Stroke::new(1.0_f32, tclone.outline_variant))
                    .corner_radius(egui::CornerRadius::same(14))
                    .inner_margin(egui::Margin::symmetric(10, 10));

                editor_frame.show(ui, |ui| {
                    let large_file = tab.content.len() > MAX_HIGHLIGHT_BYTES
                        || (tab.content.as_bytes().iter().filter(|&&b| b == b'\n').count() + 1) > MAX_HIGHLIGHT_LINES;
                    if large_file {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Large file mode: syntax highlight is simplified for performance.").small().color(tclone.warn));
                        });
                        ui.add_space(4.0);
                    }

                    egui::ScrollArea::both().auto_shrink([false; 2]).show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            if line_numbers {
                                let line_count = tab.line_count();
                                let font_bits = font_size.to_bits();
                                let cache_ok = tab.line_cache.line_count == line_count && tab.line_cache.font_size_bits == font_bits;
                                if !cache_ok {
                                    // Build line numbers without per-line format allocations.
                                    let mut nums = String::with_capacity(line_count * 5);
                                    let mut i = 1usize;
                                    while i <= line_count {
                                        use std::fmt::Write as _;
                                        let _ = write!(&mut nums, "{i}\n");
                                        i += 1;
                                    }
                                    tab.line_cache = LineNumberCache { line_count, font_size_bits: font_bits, text: nums };
                                }
                                ui.add(
                                    egui::TextEdit::multiline(&mut tab.line_cache.text)
                                        .font(FontId::monospace(font_size))
                                        .desired_width(52.0)
                                        .interactive(false)
                                        .frame(false)
                                        .text_color(tclone.on_surface_variant),
                                );
                                ui.add_space(6.0);
                                ui.separator();
                                ui.add_space(6.0);
                            }

                            let font_bits = font_size.to_bits();
                            let cache_key_matches = tab.highlight.ready
                                && tab.highlight.revision == tab.revision
                                && tab.highlight.language == tab.language
                                && tab.highlight.dark_mode == dark
                                && tab.highlight.font_size_bits == font_bits
                                && tab.highlight.text_len == tab.content.len()
                                && tab.highlight.plain == large_file;

                            if !cache_key_matches {
                                let job = if large_file {
                                    build_plain_text_job(&tab.content, font_size, ui.visuals().text_color())
                                } else {
                                    build_highlight_job(syntax_set, theme_set, &tab.content, &tab.language, font_size, dark, ui.visuals().text_color())
                                };
                                tab.highlight = HighlightCache {
                                    revision: tab.revision,
                                    language: tab.language.clone(),
                                    dark_mode: dark,
                                    font_size_bits: font_bits,
                                    text_len: tab.content.len(),
                                    plain: large_file,
                                    job,
                                    ready: true,
                                };
                            }

                            let cached_job = tab.highlight.job.clone();
                            let mut layouter = |ui: &egui::Ui, _text: &str, wrap_width: f32| {
                                let mut job = cached_job.clone();
                                if word_wrap {
                                    job.wrap.max_width = wrap_width;
                                } else {
                                    job.wrap.max_width = f32::INFINITY;
                                }
                                ui.fonts(|f| f.layout_job(job))
                            };

                            let output = egui::TextEdit::multiline(&mut tab.content)
                                .font(FontId::monospace(font_size))
                                .code_editor()
                                .desired_width(f32::INFINITY)
                                .desired_rows(34)
                                .lock_focus(true)
                                .frame(false)
                                .layouter(&mut layouter)
                                .show(ui);

                            if output.response.changed() {
                                tab.dirty = true;
                                tab.bump_revision();
                                if self.settings.auto_detect_language && tab.path.is_none() {
                                    let detected = detect_language_from_content(&tab.content);
                                    if detected != "Plain Text" && detected != tab.language {
                                        tab.language = detected;
                                    }
                                }
                            }

                            // Tab key is handled by egui focus in many layouts; keep simple (no forced insertion).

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
                let label = if dirty { format!("* {title}") } else { title.clone() };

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
                        let resp = ui.add(btn).on_hover_text(format!("{title}  |  {lang}"));
                        if resp.clicked() {
                            to_activate = Some(i);
                        }
                        let close = egui::Button::new(RichText::new("x").size(12.0).color(t.on_surface_variant))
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

    fn refresh_explorer(&mut self, force: bool) {
        let should = force
            || self.explorer_entries.is_empty()
            || self
                .explorer_last_refresh
                .map(|t| t.elapsed() >= Duration::from_secs(EXPLORER_REFRESH_SECS))
                .unwrap_or(true);
        if !should {
            return;
        }
        let mut entries: Vec<FileEntry> = std::fs::read_dir(&self.explorer_dir)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with(".git") || name == "target" || name == ".opencode" {
                    return None;
                }
                let is_dir = path.is_dir();
                Some(FileEntry { name, path, is_dir })
            })
            .collect();
        entries.sort_by(|a, b| (!a.is_dir).cmp(&(!b.is_dir)).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
        entries.truncate(200);
        self.explorer_entries = entries;
        self.explorer_last_refresh = Some(Instant::now());
    }

    fn draw_explorer(&mut self, ui: &mut egui::Ui, t: &theme::MaterialTheme) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Explorer").strong().color(t.on_surface));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Refresh").clicked() {
                    self.refresh_explorer(true);
                }
            });
        });
        ui.label(RichText::new(self.explorer_dir.display().to_string()).small().color(t.on_surface_variant));
        ui.add_space(6.0);

        self.refresh_explorer(false);

        let mut open_path: Option<PathBuf> = None;
        let mut nav_dir: Option<PathBuf> = None;
        egui::ScrollArea::vertical().max_height(300.0).auto_shrink([false; 2]).show(ui, |ui| {
            for entry in &self.explorer_entries {
                let label = if entry.is_dir {
                    format!("[+] {}", entry.name)
                } else {
                    format!("     {}", entry.name)
                };
                let response = ui.selectable_label(false, label);
                if response.clicked() {
                    if entry.is_dir {
                        nav_dir = Some(entry.path.clone());
                    } else {
                        open_path = Some(entry.path.clone());
                    }
                }
            }
        });

        if let Some(path) = open_path {
            self.open_path(path);
        }
        // Directory navigation via explicit parent button
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.small_button("Up").clicked() {
                if let Some(parent) = self.explorer_dir.parent() {
                    nav_dir = Some(parent.to_path_buf());
                }
            }
            if ui.small_button("Open folder...").clicked() {
                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                    nav_dir = Some(folder);
                }
            }
        });
        if let Some(dir) = nav_dir {
            self.explorer_dir = dir;
            self.refresh_explorer(true);
        }

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(8.0);
        ui.label(RichText::new("Recent files").strong().color(t.on_surface));
        if self.settings.recent_files.is_empty() {
            ui.label(RichText::new("No recent files").small().color(t.on_surface_variant));
        } else {
            let recent: Vec<String> = self.settings.recent_files.iter().take(8).cloned().collect();
            let mut open_recent: Option<PathBuf> = None;
            let mut missing: Option<String> = None;
            for p in &recent {
                let pb = PathBuf::from(p);
                let name = pb.file_name().and_then(|s| s.to_str()).unwrap_or(p.as_str()).to_string();
                if ui.small_button(&name).on_hover_text(p.as_str()).clicked() {
                    if pb.exists() {
                        open_recent = Some(pb);
                    } else {
                        missing = Some(p.clone());
                    }
                }
            }
            if let Some(pb) = open_recent {
                self.open_path(pb);
            }
            if let Some(m) = missing {
                self.status = format!("File not found: {m}");
            }
        }
    }

    fn draw_settings(&mut self, ui: &mut egui::Ui, t: &theme::MaterialTheme) {
        ui.label(RichText::new("Settings").strong().size(18.0).color(t.on_surface));
        ui.label(RichText::new("Material You / Liquid Glass").small().color(t.on_surface_variant));
        ui.add_space(10.0);

        egui::Frame::new()
            .fill(t.surface_container_low)
            .stroke(Stroke::new(1.0_f32, t.outline_variant))
            .corner_radius(egui::CornerRadius::same(14))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.label(RichText::new("Appearance").strong().color(t.on_surface));
                ui.add_space(6.0);
                ui.label(RichText::new("Seed color").small().color(t.on_surface_variant));
                let mut rgb = self.settings.seed_color;
                if ui.color_edit_button_srgb(&mut rgb).changed() {
                    self.settings.seed_color = rgb;
                    self.mark_settings_dirty();
                    self.refresh_theme();
                }
                ui.add_space(8.0);

                let mut changed = false;
                changed |= ui.checkbox(&mut self.settings.dark_mode, "Dark mode").changed();
                changed |= ui.checkbox(&mut self.settings.line_numbers, "Line numbers").changed();
                changed |= ui.checkbox(&mut self.settings.word_wrap, "Word wrap").changed();
                changed |= ui.checkbox(&mut self.settings.show_sidebar, "Show sidebar").changed();
                changed |= ui.checkbox(&mut self.settings.show_bottom_panel, "Show bottom panel").changed();
                changed |= ui.checkbox(&mut self.settings.auto_detect_language, "Auto-detect language").changed();
                if changed {
                    self.mark_settings_dirty();
                }
            });

        ui.add_space(10.0);
        egui::Frame::new()
            .fill(t.surface_container_low)
            .stroke(Stroke::new(1.0_f32, t.outline_variant))
            .corner_radius(egui::CornerRadius::same(14))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.label(RichText::new("Editor").strong().color(t.on_surface));
                ui.add_space(6.0);
                ui.label("Font size");
                if ui.add(egui::Slider::new(&mut self.settings.font_size, 10.0..=28.0).step_by(1.0)).changed() {
                    self.mark_settings_dirty();
                }
                ui.label("Tab size (visual setting)");
                if ui.add(egui::Slider::new(&mut self.settings.tab_size, 2..=8)).changed() {
                    self.mark_settings_dirty();
                }
            });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if material_button(ui, "Save settings", t, true).clicked() {
                self.persist_settings(true);
            }
            if material_button(ui, "Reset", t, false).clicked() {
                let account = self.settings.account.clone();
                let recent = self.settings.recent_files.clone();
                self.settings = Settings::default();
                self.settings.account = account;
                self.settings.recent_files = recent;
                self.refresh_theme();
                self.mark_settings_dirty();
                self.status = "Settings reset (account and recent files kept).".into();
            }
        });

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(8.0);
        ui.label(RichText::new("Settings file").small().color(t.on_surface_variant));
        ui.label(RichText::new(settings_path().display().to_string()).small().monospace().color(t.primary));
        ui.add_space(4.0);
        ui.label(RichText::new("Settings are saved to JSON automatically.").small().color(t.on_surface_variant));
    }

    fn draw_account(&mut self, ui: &mut egui::Ui, t: &theme::MaterialTheme) {
        ui.label(RichText::new("Account").strong().size(18.0).color(t.on_surface));
        ui.label(RichText::new("Local placeholder (no backend yet)").small().color(t.on_surface_variant));
        ui.add_space(10.0);

        egui::Frame::new()
            .fill(t.surface_container_low)
            .stroke(Stroke::new(1.0_f32, t.outline_variant))
            .corner_radius(egui::CornerRadius::same(14))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                let status_text = if self.settings.account.signed_in { "Signed in" } else { "Guest (not signed in)" };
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
                ui.label("Display name");
                let name_resp = ui.add(
                    egui::TextEdit::singleline(&mut self.settings.account.display_name)
                        .hint_text("Developer")
                        .desired_width(f32::INFINITY),
                );
                if name_resp.changed() {
                    self.mark_settings_dirty();
                }

                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    if !self.settings.account.signed_in {
                        if material_button(ui, "Sign in", t, true).clicked() {
                            let email = self.settings.account.email.trim().to_string();
                            if email.is_empty() || !email.contains('@') {
                                self.settings.account.status = "Enter a valid email to sign in.".into();
                                self.status = "Account: invalid email.".into();
                            } else {
                                self.settings.account.signed_in = true;
                                if self.settings.account.display_name.trim().is_empty() {
                                    let name = email.split('@').next().unwrap_or("User").to_string();
                                    self.settings.account.display_name = name;
                                }
                                self.settings.account.status = "Signed in (local placeholder).".into();
                                self.status = "Account: signed in (local placeholder).".into();
                                self.mark_settings_dirty();
                            }
                        }
                    } else {
                        if material_button(ui, "Sign out", t, false).clicked() {
                            self.settings.account.signed_in = false;
                            self.settings.account.status = "Signed out (local placeholder).".into();
                            self.status = "Account: signed out.".into();
                            self.mark_settings_dirty();
                        }
                    }

                    if material_button(ui, "Sync", t, false).clicked() {
                        self.sync_account_stub();
                    }
                });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(6.0);
                ui.label(RichText::new("Status").small().color(t.on_surface_variant));
                ui.label(RichText::new(if self.settings.account.status.is_empty() { "No activity yet".to_string() } else { self.settings.account.status.clone() }).color(t.on_surface));
                ui.add_space(4.0);
                ui.label(RichText::new("Last sync").small().color(t.on_surface_variant));
                ui.label(RichText::new(if self.settings.account.last_sync.is_empty() { "Never".to_string() } else { self.settings.account.last_sync.clone() }).color(t.on_surface));
            });

        ui.add_space(10.0);
        ui.label(RichText::new("Note: this is a local UI stub. A real backend can be connected later.").small().color(t.on_surface_variant));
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

fn build_plain_text_job(text: &str, font_size: f32, color: Color32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: FontId::monospace(font_size),
            color,
            ..Default::default()
        },
    );
    job
}

fn build_highlight_job(
    syntax_set: &SyntaxSet,
    theme_set: &ThemeSet,
    text: &str,
    language: &str,
    font_size: f32,
    dark: bool,
    fallback_color: Color32,
) -> egui::text::LayoutJob {
    let syntax = syntax_set
        .find_syntax_by_name(language)
        .or_else(|| syntax_set.find_syntax_by_extension(&language.to_lowercase()))
        .or_else(|| syntax_set.find_syntax_by_token(&language.to_lowercase()))
        .unwrap_or_else(|| syntax_set.find_syntax_plain_text());

    let theme_name = pick_syntect_theme(theme_set, dark);
    let Some(theme) = theme_set.themes.get(theme_name).or_else(|| theme_set.themes.values().next()) else {
        return build_plain_text_job(text, font_size, fallback_color);
    };

    let mut h = HighlightLines::new(syntax, theme);
    let mut job = egui::text::LayoutJob::default();

    for line in LinesWithEndings::from(text) {
        let ranges = h.highlight_line(line, syntax_set).unwrap_or_default();
        for (style, part) in ranges {
            let fg = style.foreground;
            let color = Color32::from_rgb(fg.r, fg.g, fg.b);
            let mut fmt = egui::TextFormat {
                font_id: FontId::monospace(font_size),
                color,
                ..Default::default()
            };
            if style.font_style.contains(FontStyle::ITALIC) {
                fmt.italics = true;
            }
            if style.font_style.contains(FontStyle::UNDERLINE) {
                fmt.underline = Stroke::new(1.0_f32, color);
            }
            // Bold is not directly represented in egui TextFormat; color/style carry emphasis.
            job.append(part, 0.0, fmt);
        }
    }

    if text.is_empty() {
        job.append(
            "",
            0.0,
            egui::TextFormat {
                font_id: FontId::monospace(font_size),
                color: fallback_color,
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
