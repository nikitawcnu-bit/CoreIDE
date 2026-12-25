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
const SETTINGS_SAVE_DEBOUNCE_MS: u64 = 800;
const MAX_RECENT_FILES: usize = 12;
const MAX_LOG_LINES: usize = 200;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 900.0])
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

fn default_true() -> bool { true }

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
        let title = path.file_name().and_then(|s| s.to_str()).unwrap_or("untitled").to_string();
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
            content: String::from("// Welcome to CoreIDE\nfn main() {\n    println!(\"Hello from CoreIDE!\");\n}\n"),
            dirty: false,
            language: "Rust".to_string(),
            cursor_line: 1,
            cursor_col: 1,
            revision: 1,
            highlight: HighlightCache::default(),
            line_cache: LineNumberCache::default(),
        }
    }

    fn line_count(&self) -> usize { count_lines(&self.content) }
    fn display_name(&self) -> String {
        if self.dirty { format!("* {}", self.title) } else { self.title.clone() }
    }
    fn bump_revision(&mut self) { self.revision = self.revision.wrapping_add(1); }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BottomTab { Terminal, Problems, Output }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SidebarTab { Explorer, Settings, Account }

#[derive(Debug, Clone)]
struct CommandAction {
    id: &'static str,
    label: &'static str,
    detail: &'static str,
}

fn command_actions() -> &'static [CommandAction] {
    &[
        CommandAction { id: "open", label: "Open file", detail: "Ctrl+O" },
        CommandAction { id: "open_folder", label: "Open folder", detail: "Set explorer root folder" },
        CommandAction { id: "save", label: "Save file", detail: "Ctrl+S" },
        CommandAction { id: "save_as", label: "Save as", detail: "Ctrl+Shift+S" },
        CommandAction { id: "new", label: "New tab", detail: "Ctrl+N" },
        CommandAction { id: "close_tab", label: "Close tab", detail: "Ctrl+W" },
        CommandAction { id: "next_tab", label: "Next tab", detail: "Ctrl+Tab" },
        CommandAction { id: "prev_tab", label: "Previous tab", detail: "Ctrl+Shift+Tab" },
        CommandAction { id: "find", label: "Find in file", detail: "Ctrl+F" },
        CommandAction { id: "toggle_sidebar", label: "Toggle sidebar", detail: "Show or hide sidebar" },
        CommandAction { id: "toggle_panel", label: "Toggle bottom panel", detail: "Show or hide bottom panel" },
        CommandAction { id: "toggle_wrap", label: "Toggle word wrap", detail: "Enable or disable word wrap" },
        CommandAction { id: "toggle_theme", label: "Toggle theme", detail: "Switch dark/light" },
        CommandAction { id: "settings", label: "Open settings", detail: "Ctrl+," },
        CommandAction { id: "account", label: "Open account", detail: "Show account panel" },
        CommandAction { id: "explorer", label: "Open explorer", detail: "Show explorer panel" },
        CommandAction { id: "sync", label: "Sync account", detail: "Local placeholder" },
        CommandAction { id: "clear_recent", label: "Clear recent files", detail: "Remove recent files list" },
    ]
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
    style_key: Option<(u32, bool, [u8; 3])>,
    // UX additions
    command_palette_open: bool,
    command_palette_query: String,
    command_palette_selected: usize,
    find_open: bool,
    find_query: String,
    find_match_index: usize,
    find_matches: Vec<usize>,
    find_jump: Option<usize>,
    find_focus_next: bool,
    action_log: Vec<String>,
    pending_close_tab: Option<usize>,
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
            status: settings_msg.clone(),
            syntax_set,
            theme_set,
            new_file_counter: 1,
            bottom_tab: BottomTab::Output,
            sidebar_tab: SidebarTab::Explorer,
            command_input: String::new(),
            command_hint: String::from("Tip: Ctrl+P command palette, Ctrl+F find, Ctrl+S save"),
            settings_dirty: false,
            last_settings_save_ms: now_ms(),
            explorer_entries: Vec::new(),
            explorer_last_refresh: None,
            explorer_dir: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            style_key: None,
            command_palette_open: false,
            command_palette_query: String::new(),
            command_palette_selected: 0,
            find_open: false,
            find_query: String::new(),
            find_match_index: 0,
            find_matches: Vec::new(),
            find_jump: None,
            find_focus_next: false,
            action_log: Vec::new(),
            pending_close_tab: None,
        };
        app.log(settings_msg);

        if let Ok(tab) = EditorTab::from_path(PathBuf::from("README.md")) {
            app.tabs.insert(0, tab);
            app.active_tab = 0;
        }
        let recent = app.settings.recent_files.clone();
        for p in recent.iter().rev().take(3) {
            let pb = PathBuf::from(p);
            if pb.exists() && !app.tabs.iter().any(|t| t.path.as_ref() == Some(&pb)) {
                if let Ok(tab) = EditorTab::from_path(pb) {
                    app.tabs.push(tab);
                }
            }
        }
        if app.active_tab >= app.tabs.len() { app.active_tab = 0; }
        app
    }

    fn theme(&self) -> &theme::MaterialTheme { &self.cached_theme }

    fn refresh_theme(&mut self) {
        if self.cached_theme_seed != self.settings.seed_color || self.cached_theme_dark != self.settings.dark_mode {
            self.cached_theme = theme::MaterialTheme::from_seed(self.settings.seed_color, self.settings.dark_mode);
            self.cached_theme_seed = self.settings.seed_color;
            self.cached_theme_dark = self.settings.dark_mode;
        }
    }

    fn active_tab(&self) -> Option<&EditorTab> { self.tabs.get(self.active_tab) }

    fn log(&mut self, msg: impl Into<String>) {
        let msg = msg.into();
        if msg.is_empty() { return; }
        self.status = msg.clone();
        self.action_log.push(format!("[{}] {}", now_human_timestamp(), msg));
        if self.action_log.len() > MAX_LOG_LINES {
            let drop_n = self.action_log.len() - MAX_LOG_LINES;
            self.action_log.drain(0..drop_n);
        }
    }

    fn mark_settings_dirty(&mut self) { self.settings_dirty = true; }

    fn persist_settings(&mut self, force: bool) {
        let now = now_ms();
        if !self.settings_dirty && !force { return; }
        if !force && now.saturating_sub(self.last_settings_save_ms) < SETTINGS_SAVE_DEBOUNCE_MS { return; }
        match save_settings(&self.settings) {
            Ok(path) => {
                self.settings_dirty = false;
                self.last_settings_save_ms = now;
                if force { self.status = format!("Settings saved: {}", path.display()); }
            }
            Err(e) => {
                self.status = format!("Settings save error: {e}");
                self.last_settings_save_ms = now;
            }
        }
    }

    fn push_recent_file(&mut self, path: &Path) {
        let s = path.to_string_lossy().to_string();
        self.settings.recent_files.retain(|x| x != &s);
        self.settings.recent_files.insert(0, s);
        if self.settings.recent_files.len() > MAX_RECENT_FILES {
            self.settings.recent_files.truncate(MAX_RECENT_FILES);
        }
        self.mark_settings_dirty();
    }

    fn open_file_dialog(&mut self) {
        if let Some(path) = FileDialog::new().pick_file() {
            self.open_path(path);
        }
    }

    fn open_folder_dialog(&mut self) {
        if let Some(folder) = FileDialog::new().pick_folder() {
            self.explorer_dir = folder;
            self.refresh_explorer(true);
            self.sidebar_tab = SidebarTab::Explorer;
            self.settings.show_sidebar = true;
            self.log(format!("Folder: {}", self.explorer_dir.display()));
        }
    }

    fn open_path(&mut self, path: PathBuf) {
        if path.is_dir() {
            self.explorer_dir = path;
            self.refresh_explorer(true);
            self.sidebar_tab = SidebarTab::Explorer;
            self.settings.show_sidebar = true;
            self.log(format!("Folder: {}", self.explorer_dir.display()));
            return;
        }
        if let Some((idx, _)) = self.tabs.iter().enumerate().find(|(_, t)| t.path.as_ref() == Some(&path)) {
            self.pending_close_tab = None;
            self.active_tab = idx;
            self.invalidate_find();
            if self.find_open { self.recompute_find_matches(); }
            self.log(format!("Already open: {}", path.display()));
            return;
        }
        match EditorTab::from_path(path.clone()) {
            Ok(tab) => {
                self.push_recent_file(&path);
                self.tabs.push(tab);
                self.active_tab = self.tabs.len() - 1;
                self.pending_close_tab = None;
                self.invalidate_find();
                if self.find_open { self.recompute_find_matches(); }
                self.log(format!("Opened: {}", path.display()));
            }
            Err(e) => self.log(format!("Open error: {e}")),
        }
    }

    fn save_active(&mut self) {
        let Some(tab_index) = self.tabs.get(self.active_tab).map(|_| self.active_tab) else { return; };
        let (path, content) = {
            let tab = &self.tabs[tab_index];
            (tab.path.clone(), tab.content.clone())
        };
        let path = if let Some(p) = path {
            p
        } else {
            let Some(tab) = self.tabs.get(tab_index) else { return; };
            let Some(p) = FileDialog::new().set_file_name(&tab.title).save_file() else {
                self.status = "Save cancelled.".to_string();
                return;
            };
            p
        };
        self.write_tab_to_path(tab_index, path, content);
    }

    fn save_active_as(&mut self) {
        let Some(tab_index) = self.tabs.get(self.active_tab).map(|_| self.active_tab) else { return; };
        let (default_name, content) = {
            let tab = &self.tabs[tab_index];
            (tab.title.clone(), tab.content.clone())
        };
        let Some(path) = FileDialog::new().set_file_name(&default_name).save_file() else {
            self.status = "Save cancelled.".to_string();
            return;
        };
        self.write_tab_to_path(tab_index, path, content);
    }

    fn write_tab_to_path(&mut self, tab_index: usize, path: PathBuf, content: String) {
        match fs::write(&path, &content) {
            Ok(_) => {
                let detected = detect_language(&path, &content);
                if let Some(tab) = self.tabs.get_mut(tab_index) {
                    tab.dirty = false;
                    tab.path = Some(path.clone());
                    tab.title = path.file_name().and_then(|s| s.to_str()).unwrap_or("untitled").to_string();
                    if self.settings.auto_detect_language || tab.language == "Plain Text" {
                        tab.language = detected;
                    }
                }
                self.pending_close_tab = None;
                self.push_recent_file(&path);
                self.refresh_explorer(false);
                self.log(format!("Saved: {}", path.display()));
            }
            Err(e) => self.log(format!("Save error: {e}")),
        }
    }

    fn new_tab(&mut self) {
        self.new_file_counter += 1;
        self.tabs.push(EditorTab::untitled(self.new_file_counter));
        self.active_tab = self.tabs.len() - 1;
        self.pending_close_tab = None;
        self.invalidate_find();
        if self.find_open { self.recompute_find_matches(); }
        self.log("New tab created");
    }

    fn close_tab(&mut self, idx: usize) {
        if self.tabs.len() <= 1 || idx >= self.tabs.len() { return; }
        let (title, dirty) = {
            let tab = &self.tabs[idx];
            (tab.title.clone(), tab.dirty)
        };
        if dirty && self.pending_close_tab != Some(idx) {
            self.pending_close_tab = Some(idx);
            self.status = format!("Unsaved changes in {title}. Press close again to discard.");
            return;
        }
        self.pending_close_tab = None;
        self.tabs.remove(idx);
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        } else if self.active_tab > idx {
            self.active_tab -= 1;
        }
        self.invalidate_find();
        if self.find_open { self.recompute_find_matches(); }
        self.log(format!("Closed tab: {title}"));
    }

    fn close_active_tab(&mut self) {
        let idx = self.active_tab;
        self.close_tab(idx);
    }

    fn next_tab(&mut self) {
        if !self.tabs.is_empty() {
            self.pending_close_tab = None;
            self.active_tab = (self.active_tab + 1) % self.tabs.len();
            self.invalidate_find();
            if self.find_open { self.recompute_find_matches(); }
        }
    }

    fn prev_tab(&mut self) {
        if !self.tabs.is_empty() {
            self.pending_close_tab = None;
            self.active_tab = if self.active_tab == 0 { self.tabs.len() - 1 } else { self.active_tab - 1 };
            self.invalidate_find();
            if self.find_open { self.recompute_find_matches(); }
        }
    }

    fn toggle_theme(&mut self) {
        self.settings.dark_mode = !self.settings.dark_mode;
        self.refresh_theme();
        self.mark_settings_dirty();
        self.log(format!("Theme: {}", if self.settings.dark_mode { "dark" } else { "light" }));
    }

    fn sync_account_stub(&mut self) {
        if !self.settings.account.signed_in {
            self.settings.account.status = "Not signed in.".to_string();
            self.log("Sync unavailable: sign in first");
            return;
        }
        self.settings.account.last_sync = now_human_timestamp();
        self.settings.account.status = "Synced (local placeholder).".to_string();
        self.mark_settings_dirty();
        self.log("Sync completed (local placeholder)");
    }

    fn execute_command(&mut self, raw: &str) {
        let cmd = raw.trim();
        if cmd.is_empty() { return; }
        let lower = cmd.to_lowercase();
        match lower.as_str() {
            "help" | "?" => {
                self.log("Commands: open, open folder, save, save as, new, close, next, prev, find, settings, account, explorer, theme dark/light, font +/-, wrap, sidebar, panel, sync, clear recent");
            }
            "settings" => { self.sidebar_tab = SidebarTab::Settings; self.settings.show_sidebar = true; self.log("Settings opened"); }
            "account" => { self.sidebar_tab = SidebarTab::Account; self.settings.show_sidebar = true; self.log("Account opened"); }
            "explorer" => { self.sidebar_tab = SidebarTab::Explorer; self.settings.show_sidebar = true; self.log("Explorer opened"); }
            "new" => self.new_tab(),
            "open" => self.open_file_dialog(),
            "open folder" | "folder" => self.open_folder_dialog(),
            "save" => self.save_active(),
            "save as" | "saveas" => self.save_active_as(),
            "close" | "close tab" => self.close_active_tab(),
            "next" | "next tab" => self.next_tab(),
            "prev" | "previous" | "prev tab" => self.prev_tab(),
            "find" => { self.find_open = true; self.find_focus_next = true; self.recompute_find_matches(); self.log("Find bar opened"); }
            "theme dark" | "dark" => { self.settings.dark_mode = true; self.refresh_theme(); self.mark_settings_dirty(); self.log("Theme: dark"); }
            "theme light" | "light" => { self.settings.dark_mode = false; self.refresh_theme(); self.mark_settings_dirty(); self.log("Theme: light"); }
            "theme" | "toggle theme" => self.toggle_theme(),
            "font +" | "font+" | "zoom in" => { self.settings.font_size = (self.settings.font_size + 1.0).min(28.0); self.mark_settings_dirty(); self.log(format!("Font size: {}", self.settings.font_size as i32)); }
            "font -" | "font-" | "zoom out" => { self.settings.font_size = (self.settings.font_size - 1.0).max(10.0); self.mark_settings_dirty(); self.log(format!("Font size: {}", self.settings.font_size as i32)); }
            "wrap" => { self.settings.word_wrap = !self.settings.word_wrap; self.mark_settings_dirty(); self.log(format!("Word wrap: {}", on_off(self.settings.word_wrap))); }
            "sidebar" => { self.settings.show_sidebar = !self.settings.show_sidebar; self.mark_settings_dirty(); self.log(format!("Sidebar: {}", on_off(self.settings.show_sidebar))); }
            "panel" => { self.settings.show_bottom_panel = !self.settings.show_bottom_panel; self.mark_settings_dirty(); self.log(format!("Bottom panel: {}", on_off(self.settings.show_bottom_panel))); }
            "sync" => self.sync_account_stub(),
            "clear recent" => { self.settings.recent_files.clear(); self.mark_settings_dirty(); self.log("Recent files cleared"); }
            _ => {
                // quick open by path
                let pb = PathBuf::from(cmd);
                if pb.exists() && pb.is_file() {
                    self.open_path(pb);
                } else {
                    self.log(format!("Unknown command: {cmd}"));
                    self.command_hint = "Type 'help' for commands. Ctrl+P opens command palette.".into();
                }
            }
        }
    }

    fn run_action(&mut self, action_id: &str) {
        match action_id {
            "open" => self.open_file_dialog(),
            "open_folder" => self.open_folder_dialog(),
            "save" => self.save_active(),
            "save_as" => self.save_active_as(),
            "new" => self.new_tab(),
            "close_tab" => self.close_active_tab(),
            "next_tab" => self.next_tab(),
            "prev_tab" => self.prev_tab(),
            "find" => { self.find_open = true; self.find_focus_next = true; self.recompute_find_matches(); }
            "toggle_sidebar" => { self.settings.show_sidebar = !self.settings.show_sidebar; self.mark_settings_dirty(); self.log(format!("Sidebar: {}", on_off(self.settings.show_sidebar))); }
            "toggle_panel" => { self.settings.show_bottom_panel = !self.settings.show_bottom_panel; self.mark_settings_dirty(); self.log(format!("Bottom panel: {}", on_off(self.settings.show_bottom_panel))); }
            "toggle_wrap" => { self.settings.word_wrap = !self.settings.word_wrap; self.mark_settings_dirty(); self.log(format!("Word wrap: {}", on_off(self.settings.word_wrap))); }
            "toggle_theme" => self.toggle_theme(),
            "settings" => { self.sidebar_tab = SidebarTab::Settings; self.settings.show_sidebar = true; }
            "account" => { self.sidebar_tab = SidebarTab::Account; self.settings.show_sidebar = true; }
            "explorer" => { self.sidebar_tab = SidebarTab::Explorer; self.settings.show_sidebar = true; }
            "sync" => self.sync_account_stub(),
            "clear_recent" => { self.settings.recent_files.clear(); self.mark_settings_dirty(); self.log("Recent files cleared"); }
            _ => {}
        }
    }

    fn invalidate_find(&mut self) {
        self.find_matches.clear();
        self.find_match_index = 0;
    }

    fn recompute_find_matches(&mut self) {
        self.invalidate_find();
        if self.find_query.is_empty() { return; }
        let Some(tab) = self.active_tab() else { return; };
        let hay = tab.content.to_lowercase();
        let needle = self.find_query.to_lowercase();
        if needle.is_empty() { return; }
        let mut start = 0usize;
        while let Some(pos) = hay[start..].find(&needle) {
            let abs = start + pos;
            self.find_matches.push(abs);
            start = abs + needle.len().max(1);
            if self.find_matches.len() > 5000 { break; }
        }
        if self.find_match_index >= self.find_matches.len() {
            self.find_match_index = 0;
        }
    }

    fn jump_find(&mut self, forward: bool) {
        if self.find_matches.is_empty() { self.recompute_find_matches(); }
        if self.find_matches.is_empty() { self.log("No matches"); return; }
        if forward {
            self.find_match_index = (self.find_match_index + 1) % self.find_matches.len();
        } else {
            self.find_match_index = if self.find_match_index == 0 { self.find_matches.len() - 1 } else { self.find_match_index - 1 };
        }
        let byte_idx = self.find_matches[self.find_match_index];
        let result = self.active_tab().map(|tab| {
            let char_idx = byte_to_char_index(&tab.content, byte_idx);
            let (line, col) = cursor_line_col(&tab.content, char_idx);
            (char_idx, line, col)
        });
        if let Some((char_idx, line, col)) = result {
            self.find_jump = Some(char_idx);
            self.status = format!("Match {}/{} at Ln {}, Col {}", self.find_match_index + 1, self.find_matches.len(), line, col);
        }
    }
}

impl eframe::App for CoreIdeApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.persist_settings(true);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.refresh_theme();
        let t = self.theme().clone();
        let style_key = (self.settings.font_size.to_bits(), self.settings.dark_mode, self.settings.seed_color);
        if self.style_key != Some(style_key) {
            apply_material_style(ctx, &t, self.settings.font_size);
            self.style_key = Some(style_key);
        }

        // Keyboard shortcuts
        let (ctrl_s, ctrl_o, ctrl_n, ctrl_w, ctrl_tab, ctrl_shift_tab, ctrl_p, ctrl_f, ctrl_shift_s, ctrl_comma, escape) = ctx.input(|i| {
            (
                i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::S),
                i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::O),
                i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::N),
                i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::W),
                i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::Tab),
                i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::Tab),
                i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::P),
                i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::F),
                i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::S),
                i.modifiers.command && i.key_pressed(egui::Key::Comma),
                i.key_pressed(egui::Key::Escape),
            )
        });
        if ctrl_s { self.save_active(); }
        if ctrl_shift_s { self.save_active_as(); }
        if ctrl_o { self.open_file_dialog(); }
        if ctrl_n { self.new_tab(); }
        if ctrl_w { self.close_active_tab(); }
        if ctrl_tab { self.next_tab(); }
        if ctrl_shift_tab { self.prev_tab(); }
        if ctrl_p { self.command_palette_open = !self.command_palette_open; self.command_palette_query.clear(); self.command_palette_selected = 0; }
        if ctrl_f { self.find_open = true; self.find_focus_next = true; self.recompute_find_matches(); }
        if ctrl_comma { self.sidebar_tab = SidebarTab::Settings; self.settings.show_sidebar = true; }
        if escape {
            self.command_palette_open = false;
            self.command_palette_query.clear();
            self.command_palette_selected = 0;
            self.find_open = false;
        }

        // Top bar
        let top_panel = egui::TopBottomPanel::top("top_bar")
            .frame(
                glass_frame(&t, t.glass_fill(theme::GlassKind::Panel), 0, true)
                    .inner_margin(egui::Margin::symmetric(14, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("CoreIDE").size(22.0).strong().color(t.primary));
                    ui.label(RichText::new("local text editor").small().color(t.on_surface_variant));
                    ui.add_space(12.0);

                    if material_button(ui, "New", &t, true).clicked() { self.new_tab(); }
                    if material_button(ui, "Open", &t, false).clicked() { self.open_file_dialog(); }
                    if material_button(ui, "Save", &t, false).clicked() { self.save_active(); }
                    if material_button(ui, "Save As", &t, false).clicked() { self.save_active_as(); }

                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.label(RichText::new("Command").small().color(t.on_surface_variant));
                    let cmd_resp = ui.add(egui::TextEdit::singleline(&mut self.command_input).desired_width(260.0).hint_text("help / open / theme dark / font +"));
                    let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if cmd_resp.lost_focus() && enter_pressed {
                        let cmd = self.command_input.clone();
                        self.execute_command(&cmd);
                        self.command_input.clear();
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let mode_label = if self.settings.dark_mode { "Dark" } else { "Light" };
                        if material_button(ui, mode_label, &t, false).clicked() { self.toggle_theme(); }
                        if material_button(ui, "Palette", &t, false).clicked() { self.command_palette_open = true; self.command_palette_selected = 0; self.command_palette_query.clear(); }
                        if material_button(ui, "Settings", &t, false).clicked() { self.settings.show_sidebar = true; self.sidebar_tab = SidebarTab::Settings; }
                        if material_button(ui, "Account", &t, false).clicked() { self.settings.show_sidebar = true; self.sidebar_tab = SidebarTab::Account; }
                    });
                });
                ui.add_space(2.0);
                ui.label(RichText::new(&self.command_hint).small().color(t.on_surface_variant));
            });
        let top_rect = top_panel.response.rect;
        let top_painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Middle, egui::Id::new("top_glass_sheen")));
        paint_glass_sheen(&top_painter, top_rect, &t, 0);
        paint_panel_glow(&top_painter, top_rect, &t, 0);

        // Status bar
        let status_panel = egui::TopBottomPanel::bottom("status_bar")
            .frame(
                glass_frame(&t, t.glass_fill(theme::GlassKind::Panel), 0, true)
                    .inner_margin(egui::Margin::symmetric(14, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let dirty = self.active_tab().map(|tab| tab.dirty).unwrap_or(false);
                    let (line_count, cursor_line, cursor_col, lang, tab_name) = if let Some(tab) = self.active_tab() {
                        (tab.line_count(), tab.cursor_line, tab.cursor_col, tab.language.clone(), tab.display_name())
                    } else {
                        (0, 1, 1, "Plain Text".to_string(), "No file".to_string())
                    };
                    let status_color = if dirty { t.warn } else { t.on_surface_variant };
                    ui.label(RichText::new(&self.status).color(status_color).small());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("CoreIDE 0.1.0").small().color(t.on_surface_variant));
                        ui.separator();
                        ui.label(RichText::new("UTF-8").small().color(t.on_surface_variant));
                        ui.separator();
                        ui.label(RichText::new(format!("Spaces: {}", self.settings.tab_size)).small().color(t.on_surface_variant));
                        ui.separator();
                        ui.label(RichText::new(format!("Lines: {}", line_count)).small().color(t.on_surface_variant));
                        ui.separator();
                        ui.label(RichText::new(format!("Ln {}, Col {}", cursor_line, cursor_col)).small().color(t.primary));
                        ui.separator();
                        ui.label(RichText::new(if dirty { "Unsaved" } else { "Saved" }).small().color(if dirty { t.warn } else { t.ok }));
                        ui.separator();
                        ui.label(RichText::new(lang).small().color(t.secondary));
                        ui.separator();
                        ui.label(RichText::new(tab_name).small().color(t.on_surface));
                    });
                });
            });
        let status_rect = status_panel.response.rect;
        let status_painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Middle, egui::Id::new("status_glass_sheen")));
        paint_glass_sheen(&status_painter, status_rect, &t, 0);

        // Bottom panel
        if self.settings.show_bottom_panel {
            let bottom_panel = egui::TopBottomPanel::bottom("bottom_panel")
                .resizable(true)
                .default_height(190.0)
                .frame(
                    glass_frame(&t, t.glass_fill(theme::GlassKind::Panel), 0, true)
                        .inner_margin(10.0),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.bottom_tab, BottomTab::Terminal, "Terminal");
                        ui.selectable_value(&mut self.bottom_tab, BottomTab::Problems, "Problems");
                        ui.selectable_value(&mut self.bottom_tab, BottomTab::Output, "Output");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Hide").clicked() { self.settings.show_bottom_panel = false; self.mark_settings_dirty(); }
                        });
                    });
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(4.0);
                    match self.bottom_tab {
                        BottomTab::Terminal => {
                            ui.label(RichText::new("Terminal is not embedded yet.").color(t.on_surface_variant));
                            ui.add_space(4.0);
                            ui.label(RichText::new("Use your system terminal in the project folder:").small().color(t.on_surface_variant));
                            ui.monospace("cargo check");
                        }
                        BottomTab::Problems => {
                            let dirty_count = self.tabs.iter().filter(|tab| tab.dirty).count();
                            let mut large_files = 0usize;
                            let mut missing_path: Option<String> = None;
                            if let Some(tab) = self.active_tab() {
                                if tab.content.len() > MAX_HIGHLIGHT_BYTES { large_files = 1; }
                                if let Some(p) = &tab.path {
                                    if !p.exists() { missing_path = Some(p.display().to_string()); }
                                }
                            }
                            if dirty_count == 0 && large_files == 0 && missing_path.is_none() {
                                ui.label(RichText::new("No problems detected.").color(t.ok));
                            } else {
                                if dirty_count > 0 {
                                    ui.label(RichText::new(format!("Unsaved files: {dirty_count}")).color(t.warn));
                                    for tab in &self.tabs {
                                        if tab.dirty { ui.label(format!("- {} (unsaved changes)", tab.title)); }
                                    }
                                }
                                if large_files > 0 {
                                    ui.label(RichText::new("Active file is large; syntax highlighting is simplified.").color(t.warn));
                                }
                                if let Some(m) = missing_path {
                                    ui.label(RichText::new(format!("Active file path is missing on disk: {m}")).color(t.warn));
                                }
                            }
                        }
                        BottomTab::Output => {
                            ui.label(RichText::new("Activity log").strong().color(t.on_surface));
                            ui.monospace(format!("Theme: {} | Font: {} | Auto language: {}", if self.settings.dark_mode { "dark" } else { "light" }, self.settings.font_size as i32, on_off(self.settings.auto_detect_language)));
                            ui.add_space(4.0);
                            egui::ScrollArea::vertical().max_height(120.0).stick_to_bottom(true).show(ui, |ui| {
                                for line in self.action_log.iter().rev().take(60).rev() {
                                    ui.monospace(line);
                                }
                            });
                        }
                    }
                });
            let bottom_rect = bottom_panel.response.rect;
            let bottom_painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Middle, egui::Id::new("bottom_glass_sheen")));
            paint_glass_sheen(&bottom_painter, bottom_rect, &t, 0);
        }

        // Sidebar
        if self.settings.show_sidebar {
            let side_panel = egui::SidePanel::left("sidebar")
                .resizable(true)
                .default_width(300.0)
                .frame(
                    glass_frame(&t, t.glass_fill(theme::GlassKind::Panel), 0, true)
                        .inner_margin(12.0),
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
                        SidebarTab::Explorer => self.draw_explorer(ui, &t),
                        SidebarTab::Settings => self.draw_settings(ui, &t),
                        SidebarTab::Account => self.draw_account(ui, &t),
                    }
                });
            let side_rect = side_panel.response.rect;
            let side_painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Middle, egui::Id::new("sidebar_glass_sheen")));
            paint_glass_sheen(&side_painter, side_rect, &t, 0);
        }

        // Central editor
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(t.background).inner_margin(12.0))
            .show(ctx, |ui| {
                // Ambient liquid-glass backdrop (subtle, keeps readability)
                let bg_rect = ui.max_rect();
                let bg = ui.painter().clone();
                let ambient = egui::Rect::from_min_max(bg_rect.min, egui::pos2(bg_rect.max.x, bg_rect.min.y + 140.0));
                bg.rect_filled(
                    ambient,
                    egui::CornerRadius::same(0),
                    theme::with_alpha(theme::mix(t.primary, t.glass_sheen_top, if t.dark { 0.20 } else { 0.45 }), if t.dark { 10 } else { 24 }),
                );
                let ambient2 = egui::Rect::from_min_max(egui::pos2(bg_rect.min.x, bg_rect.min.y + 60.0), egui::pos2(bg_rect.max.x, bg_rect.min.y + 180.0));
                bg.rect_filled(
                    ambient2,
                    egui::CornerRadius::same(0),
                    theme::with_alpha(t.glass_sheen_top, if t.dark { 5 } else { 14 }),
                );

                self.draw_tabs(ui, &t);
                ui.add_space(8.0);

                let tclone = t.clone();
                let font_size = self.settings.font_size;
                let line_numbers = self.settings.line_numbers;
                let word_wrap = self.settings.word_wrap;
                let dark = self.settings.dark_mode;
                let tab_size = self.settings.tab_size;
                let find_open_ui = self.find_open;
                let active = self.active_tab;

                let mut find_prev_clicked = false;
                let mut find_next_clicked = false;
                let mut find_close_clicked = false;
                let mut find_query_changed = false;

                if self.tabs.get(active).is_none() { return; }

                // Editor header
                {
                    let Some(tab) = self.tabs.get_mut(active) else { return; };
                    let header = egui::Frame::new()
                        .fill(tclone.glass_card)
                        .stroke(Stroke::new(1.0_f32, tclone.interactive_stroke(theme::InteractiveState::Rest)))
                        .corner_radius(egui::CornerRadius::same(12))
                        .shadow(glass_shadow(&tclone, false))
                        .inner_margin(egui::Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                let path_text = tab.path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "(unsaved)".to_string());
                                ui.label(RichText::new(path_text.as_str()).small().color(tclone.on_surface_variant));
                                if tab.path.is_some() {
                                    if ui.small_button("Copy path").on_hover_text("Copy file path").clicked() {
                                        ui.ctx().copy_text(path_text.clone());
                                    }
                                }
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
                                    let detected = tab.path.as_ref().map(|p| detect_language(p, &tab.content)).unwrap_or_else(|| detect_language_from_content(&tab.content));
                                    tab.language = detected;
                                }
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(RichText::new(format!("Spaces: {tab_size}")).small().color(tclone.on_surface_variant));
                                    ui.separator();
                                    ui.label(RichText::new(format!("Bytes: {}", tab.content.len())).small().color(tclone.on_surface_variant));
                                });
                            });
                        });
                    paint_glass_sheen(ui.painter(), header.response.rect, &tclone, 12);
                }

                // Find bar
                if find_open_ui {
                    ui.add_space(6.0);
                    let find_frame = egui::Frame::new()
                        .fill(tclone.glass_fill(theme::GlassKind::Panel))
                        .stroke(Stroke::new(1.0_f32, tclone.interactive_stroke(theme::InteractiveState::Rest)))
                        .corner_radius(egui::CornerRadius::same(10))
                        .shadow(glass_shadow(&tclone, false))
                        .inner_margin(egui::Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new("Find").small().color(tclone.on_surface_variant));
                                let resp = ui.add(egui::TextEdit::singleline(&mut self.find_query).desired_width(240.0).hint_text("Search in file (Enter = next)"));
                                if self.find_focus_next {
                                    resp.request_focus();
                                    self.find_focus_next = false;
                                }
                                if resp.changed() { find_query_changed = true; }
                                let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                let shift = ui.input(|i| i.modifiers.shift);
                                if enter {
                                    if shift { find_prev_clicked = true; } else { find_next_clicked = true; }
                                    resp.request_focus();
                                }
                                if ui.small_button("Prev").clicked() { find_prev_clicked = true; }
                                if ui.small_button("Next").clicked() { find_next_clicked = true; }
                                if ui.small_button("Close").clicked() { find_close_clicked = true; }
                                let count = self.find_matches.len();
                                let label = if self.find_query.is_empty() {
                                    "Type to search".to_string()
                                } else if count == 0 {
                                    "No matches".to_string()
                                } else {
                                    format!("{}/{} matches", (self.find_match_index + 1).min(count), count)
                                };
                                ui.label(RichText::new(label).small().color(if count == 0 && !self.find_query.is_empty() { tclone.warn } else { tclone.on_surface_variant }));
                            });
                        });
                    paint_glass_sheen(ui.painter(), find_frame.response.rect, &tclone, 10);
                }

                if find_close_clicked { self.find_open = false; }
                if find_query_changed {
                    self.recompute_find_matches();
                    if !self.find_matches.is_empty() {
                        // Jump to first match when query changes.
                        self.find_match_index = self.find_matches.len() - 1;
                        if !find_next_clicked && !find_prev_clicked {
                            self.jump_find(true);
                        }
                    } else if !self.find_query.is_empty() {
                        self.status = "No matches".to_string();
                    }
                }
                if find_prev_clicked { self.jump_find(false); }
                if find_next_clicked { self.jump_find(true); }

                ui.add_space(8.0);

                let mut request_recompute_find = false;
                let editor_frame = egui::Frame::new()
                    .fill(tclone.glass_card)
                    .stroke(Stroke::new(1.0_f32, tclone.interactive_stroke(theme::InteractiveState::Rest)))
                    .corner_radius(egui::CornerRadius::same(14))
                    .shadow(glass_shadow(&tclone, false))
                    .inner_margin(egui::Margin::symmetric(10, 10));

                let auto_detect = self.settings.auto_detect_language;
                let find_open_ui = self.find_open;
                let find_query_snapshot = self.find_query.clone();
                let find_jump = self.find_jump.take();
                let syntax_set = &self.syntax_set;
                let theme_set = &self.theme_set;
                let Some(tab) = self.tabs.get_mut(active) else { return; };

                editor_frame.show(ui, |ui| {
                    let line_count = tab.line_count();
                    let large_file = tab.content.len() > MAX_HIGHLIGHT_BYTES || line_count > MAX_HIGHLIGHT_LINES;
                    if large_file {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Large file mode: syntax highlight simplified for performance.").small().color(tclone.warn));
                        });
                        ui.add_space(4.0);
                    }

                    egui::ScrollArea::both().auto_shrink([false; 2]).show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            if line_numbers {
                                let font_bits = font_size.to_bits();
                                if tab.line_cache.line_count != line_count || tab.line_cache.font_size_bits != font_bits {
                                    let mut nums = String::with_capacity(line_count.saturating_mul(5));
                                    for i in 1..=line_count {
                                        use std::fmt::Write as _;
                                        let _ = writeln!(&mut nums, "{i}");
                                    }
                                    tab.line_cache = LineNumberCache { line_count, font_size_bits: font_bits, text: nums };
                                }
                                let gutter_width = ((line_count.to_string().len().max(3) as f32) * font_size * 0.62 + 14.0).clamp(44.0, 90.0);
                                ui.add(
                                    egui::TextEdit::multiline(&mut tab.line_cache.text)
                                        .font(FontId::monospace(font_size))
                                        .desired_width(gutter_width)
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
                                if word_wrap { job.wrap.max_width = wrap_width; } else { job.wrap.max_width = f32::INFINITY; }
                                ui.fonts(|f| f.layout_job(job))
                            };

                            let output = egui::TextEdit::multiline(&mut tab.content)
                                .id_salt(("editor_text", active))
                                .font(FontId::monospace(font_size))
                                .code_editor()
                                .desired_width(f32::INFINITY)
                                .desired_rows(34)
                                .lock_focus(true)
                                .frame(false)
                                .layouter(&mut layouter)
                                .show(ui);

                            // Tab-to-spaces when editor focused
                            let tab_pressed = ui.input(|i| i.key_pressed(egui::Key::Tab) && !i.modifiers.shift && !i.modifiers.command);
                            if tab_pressed && output.response.has_focus() {
                                if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), output.response.id) {
                                    let cursor = state.cursor.char_range().map(|r| r.primary.index).unwrap_or_else(|| tab.content.chars().count());
                                    let insert = " ".repeat(tab_size.max(1));
                                    let byte_idx = char_to_byte_index(&tab.content, cursor);
                                    tab.content.insert_str(byte_idx, &insert);
                                    let new_cursor = cursor + insert.chars().count();
                                    let cc = egui::text::CCursor::new(new_cursor);
                                    state.cursor.set_char_range(Some(egui::text::CCursorRange::one(cc)));
                                    state.store(ui.ctx(), output.response.id);
                                    tab.dirty = true;
                                    tab.bump_revision();
                                }
                            }

                            if output.response.changed() {
                                tab.dirty = true;
                                tab.bump_revision();
                                if auto_detect && tab.path.is_none() {
                                    let detected = detect_language_from_content(&tab.content);
                                    if detected != "Plain Text" && detected != tab.language {
                                        tab.language = detected;
                                    }
                                }
                                if find_open_ui && !find_query_snapshot.is_empty() && tab.content.len() < 120_000 {
                                    request_recompute_find = true;
                                }
                            }

                            // Apply find jump
                            if let Some(char_idx) = find_jump {
                                if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), output.response.id) {
                                    let cc = egui::text::CCursor::new(char_idx.min(tab.content.chars().count()));
                                    state.cursor.set_char_range(Some(egui::text::CCursorRange::one(cc)));
                                    state.store(ui.ctx(), output.response.id);
                                }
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

                if request_recompute_find {
                    self.recompute_find_matches();
                }

            });

        // Command palette overlay
        self.draw_command_palette(ctx, &t);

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

                let (fill, stroke_color) = if active {
                    (
                        theme::mix(t.glass_panel_active, t.primary_container, 0.45),
                        t.interactive_stroke(theme::InteractiveState::Focused),
                    )
                } else {
                    (
                        t.glass_fill(theme::GlassKind::Panel),
                        t.interactive_stroke(theme::InteractiveState::Rest),
                    )
                };

                let frame = egui::Frame::new()
                    .fill(fill)
                    .stroke(Stroke::new(if active { 1.2_f32 } else { 1.0_f32 }, stroke_color))
                    .corner_radius(egui::CornerRadius::same(14))
                    .shadow(glass_shadow(t, active))
                    .inner_margin(egui::Margin::symmetric(10, 6));

                let frame_resp = frame.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let text_color = if active { t.on_surface } else { t.on_surface_variant };
                        let btn = egui::Button::new(RichText::new(label).color(text_color))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE)
                            .corner_radius(egui::CornerRadius::same(10));
                        let resp = ui.add(btn).on_hover_text(format!("{title}  |  {lang}"));
                        if resp.clicked() { to_activate = Some(i); }
                        let close = egui::Button::new(RichText::new("x").size(12.0).color(t.on_surface_variant))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE)
                            .corner_radius(egui::CornerRadius::same(8));
                        if ui.add(close).on_hover_text("Закрыть вкладку").clicked() { to_close = Some(i); }
                    });
                });

                let rect = frame_resp.response.rect;
                paint_glass_sheen(ui.painter(), rect, t, 14);
                if active {
                    // Inner glow for active tab
                    let glow_rect = rect.shrink(1.0);
                    if glow_rect.is_positive() {
                        ui.painter().rect_stroke(
                            glow_rect,
                            egui::CornerRadius::same(13),
                            Stroke::new(1.0_f32, t.inner_glow(true)),
                            egui::StrokeKind::Inside,
                        );
                    }
                    // Bottom accent line for active tab
                    let y = rect.max.y - 1.0;
                    let accent = t.accent_gradient();
                    ui.painter().line_segment(
                        [egui::pos2(rect.min.x + 10.0, y), egui::pos2(rect.max.x - 10.0, y)],
                        Stroke::new(1.5_f32, accent.border),
                    );
                }
                ui.add_space(4.0);
            }

            if let Some(i) = to_activate {
                if self.active_tab != i {
                    self.pending_close_tab = None;
                    self.active_tab = i;
                    self.invalidate_find();
                    if self.find_open { self.recompute_find_matches(); }
                }
            }
            if let Some(i) = to_close { self.close_tab(i); }

            // quick new tab button
            let plus = egui::Button::new(RichText::new("+").color(t.primary))
                .fill(t.glass_fill(theme::GlassKind::Panel))
                .stroke(Stroke::new(1.0_f32, t.interactive_stroke(theme::InteractiveState::Rest)))
                .corner_radius(egui::CornerRadius::same(12));
            let plus_resp = ui.add(plus).on_hover_text("Новая вкладка (Ctrl+N)");
            if plus_resp.clicked() { self.new_tab(); }
            if plus_resp.hovered() {
                ui.painter().rect_stroke(
                    plus_resp.rect.expand(1.0),
                    egui::CornerRadius::same(13),
                    Stroke::new(1.0_f32, t.interactive_stroke(theme::InteractiveState::Hover)),
                    egui::StrokeKind::Outside,
                );
            }
        });
    }

    fn refresh_explorer(&mut self, force: bool) {
        let should = force
            || self.explorer_entries.is_empty()
            || self.explorer_last_refresh.map(|t| t.elapsed() >= Duration::from_secs(EXPLORER_REFRESH_SECS)).unwrap_or(true);
        if !should { return; }
        let mut entries: Vec<FileEntry> = std::fs::read_dir(&self.explorer_dir)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with(".git") || name == "target" || name == ".opencode" || name == "node_modules" {
                    return None;
                }
                let is_dir = path.is_dir();
                Some(FileEntry { name, path, is_dir })
            })
            .collect();
        entries.sort_by(|a, b| (!a.is_dir).cmp(&(!b.is_dir)).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
        entries.truncate(250);
        self.explorer_entries = entries;
        self.explorer_last_refresh = Some(Instant::now());
    }

    fn draw_explorer(&mut self, ui: &mut egui::Ui, t: &theme::MaterialTheme) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Explorer").strong().color(t.on_surface));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Refresh").clicked() { self.refresh_explorer(true); }
            });
        });
        ui.label(RichText::new(self.explorer_dir.display().to_string()).small().color(t.on_surface_variant));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.small_button("Up").clicked() {
                if let Some(parent) = self.explorer_dir.parent() {
                    self.explorer_dir = parent.to_path_buf();
                    self.refresh_explorer(true);
                }
            }
            if ui.small_button("Open folder...").clicked() {
                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                    self.explorer_dir = folder;
                    self.refresh_explorer(true);
                    self.log(format!("Folder: {}", self.explorer_dir.display()));
                }
            }
            if ui.small_button("Open file...").clicked() { self.open_file_dialog(); }
            let locate_path = self.active_tab().and_then(|tab| tab.path.clone());
            if ui.small_button("Locate active").clicked() {
                if let Some(p) = locate_path {
                    if let Some(parent) = p.parent() {
                        self.explorer_dir = parent.to_path_buf();
                        self.refresh_explorer(true);
                    }
                } else {
                    self.log("Active tab has no file path yet");
                }
            }
        });
        ui.add_space(6.0);

        self.refresh_explorer(false);

        let mut open_path: Option<PathBuf> = None;
        let mut nav_dir: Option<PathBuf> = None;
        egui::ScrollArea::vertical().max_height(300.0).auto_shrink([false; 2]).show(ui, |ui| {
            if self.explorer_entries.is_empty() {
                let msg = if self.explorer_dir.exists() { "This folder is empty." } else { "Folder not found." };
                ui.label(RichText::new(msg).small().color(t.on_surface_variant));
            }
            for entry in &self.explorer_entries {
                let prefix = if entry.is_dir { "[D]" } else { "[F]" };
                let label = format!("{prefix} {}", entry.name);
                let is_active = self.active_tab().and_then(|tab| tab.path.as_ref()).map(|p| p == &entry.path).unwrap_or(false);
                let resp = ui.selectable_label(is_active, label);
                if resp.clicked() {
                    if entry.is_dir { nav_dir = Some(entry.path.clone()); } else { open_path = Some(entry.path.clone()); }
                }
                resp.on_hover_text(entry.path.display().to_string());
            }
        });

        if let Some(path) = open_path { self.open_path(path); }
        if let Some(dir) = nav_dir { self.explorer_dir = dir; self.refresh_explorer(true); }

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Recent files").strong().color(t.on_surface));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Clear").clicked() { self.settings.recent_files.clear(); self.mark_settings_dirty(); }
            });
        });
        if self.settings.recent_files.is_empty() {
            ui.label(RichText::new("No recent files").small().color(t.on_surface_variant));
        } else {
            let recent: Vec<String> = self.settings.recent_files.iter().take(10).cloned().collect();
            let mut open_recent: Option<PathBuf> = None;
            let mut missing: Option<String> = None;
            for p in &recent {
                let pb = PathBuf::from(p);
                let name = pb.file_name().and_then(|s| s.to_str()).unwrap_or(p.as_str()).to_string();
                let row = ui.small_button(&name).on_hover_text(p.as_str());
                if row.clicked() {
                    if pb.exists() { open_recent = Some(pb); } else { missing = Some(p.clone()); }
                }
            }
            if let Some(pb) = open_recent { self.open_path(pb); }
            if let Some(m) = missing {
                self.settings.recent_files.retain(|x| x != &m);
                self.mark_settings_dirty();
                self.log(format!("File not found (removed from recent): {m}"));
            }
        }
    }

    fn draw_settings(&mut self, ui: &mut egui::Ui, t: &theme::MaterialTheme) {
        ui.label(RichText::new("Settings").strong().size(18.0).color(t.on_surface));
        ui.label(RichText::new("Changes are saved to a local settings file.").small().color(t.on_surface_variant));
        ui.add_space(10.0);

        egui::Frame::new()
            .fill(t.glass_card)
            .stroke(Stroke::new(1.0_f32, t.interactive_stroke(theme::InteractiveState::Rest)))
            .corner_radius(egui::CornerRadius::same(14))
            .shadow(glass_shadow(t, false))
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
                if changed { self.mark_settings_dirty(); self.refresh_theme(); }
            });

        ui.add_space(10.0);
        egui::Frame::new()
            .fill(t.glass_card)
            .stroke(Stroke::new(1.0_f32, t.interactive_stroke(theme::InteractiveState::Rest)))
            .corner_radius(egui::CornerRadius::same(14))
            .shadow(glass_shadow(t, false))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.label(RichText::new("Editor").strong().color(t.on_surface));
                ui.add_space(6.0);
                if ui.add(egui::Slider::new(&mut self.settings.font_size, 10.0..=28.0).step_by(1.0).text("Font size")).changed() { self.mark_settings_dirty(); }
                if ui.add(egui::Slider::new(&mut self.settings.tab_size, 2..=8).text("Tab size")).changed() { self.mark_settings_dirty(); }
            });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if material_button(ui, "Save settings", t, true).clicked() { self.persist_settings(true); self.log("Settings saved"); }
            if material_button(ui, "Reset", t, false).clicked() {
                let account = self.settings.account.clone();
                let recent = self.settings.recent_files.clone();
                self.settings = Settings::default();
                self.settings.account = account;
                self.settings.recent_files = recent;
                self.refresh_theme();
                self.mark_settings_dirty();
                self.log("Settings reset (account and recent files kept)");
            }
        });

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(8.0);
        ui.label(RichText::new("Settings file").small().color(t.on_surface_variant));
        ui.label(RichText::new(settings_path().display().to_string()).small().monospace().color(t.primary));
        ui.add_space(4.0);
        ui.label(RichText::new("Settings autosave is debounced while you edit.").small().color(t.on_surface_variant));
        ui.add_space(8.0);
        ui.label(RichText::new("Shortcuts: Ctrl+S save, Ctrl+O open, Ctrl+N new, Ctrl+W close, Ctrl+P palette, Ctrl+F find, Ctrl+Tab next tab").small().color(t.on_surface_variant));
    }

    fn draw_account(&mut self, ui: &mut egui::Ui, t: &theme::MaterialTheme) {
        ui.label(RichText::new("Account").strong().size(18.0).color(t.on_surface));
        ui.label(RichText::new("Local placeholder (no backend yet)").small().color(t.on_surface_variant));
        ui.add_space(10.0);

        egui::Frame::new()
            .fill(t.glass_card)
            .stroke(Stroke::new(1.0_f32, t.interactive_stroke(theme::InteractiveState::Rest)))
            .corner_radius(egui::CornerRadius::same(14))
            .shadow(glass_shadow(t, false))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                let status_text = if self.settings.account.signed_in { "Signed in" } else { "Guest (not signed in)" };
                ui.label(RichText::new(status_text).color(if self.settings.account.signed_in { t.ok } else { t.warn }));
                ui.add_space(8.0);

                ui.label("Email");
                let email_resp = ui.add(egui::TextEdit::singleline(&mut self.settings.account.email).hint_text("you@example.com").desired_width(f32::INFINITY));
                if email_resp.changed() { self.mark_settings_dirty(); }

                ui.add_space(6.0);
                ui.label("Display name");
                let name_resp = ui.add(egui::TextEdit::singleline(&mut self.settings.account.display_name).hint_text("Developer").desired_width(f32::INFINITY));
                if name_resp.changed() { self.mark_settings_dirty(); }

                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    if !self.settings.account.signed_in {
                        if material_button(ui, "Sign in", t, true).clicked() {
                            let email = self.settings.account.email.trim().to_string();
                            if email.is_empty() || !email.contains('@') {
                                self.settings.account.status = "Enter a valid email to sign in.".into();
                                self.log("Account: invalid email");
                            } else {
                                self.settings.account.signed_in = true;
                                if self.settings.account.display_name.trim().is_empty() {
                                    let name = email.split('@').next().unwrap_or("User").to_string();
                                    self.settings.account.display_name = name;
                                }
                                self.settings.account.status = "Signed in (local placeholder).".into();
                                self.mark_settings_dirty();
                                self.log("Account: signed in (local placeholder)");
                            }
                        }
                    } else {
                        if material_button(ui, "Sign out", t, false).clicked() {
                            self.settings.account.signed_in = false;
                            self.settings.account.status = "Signed out (local placeholder).".into();
                            self.mark_settings_dirty();
                            self.log("Account: signed out");
                        }
                    }
                    if material_button(ui, "Sync", t, false).clicked() { self.sync_account_stub(); }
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

    fn draw_command_palette(&mut self, ctx: &egui::Context, t: &theme::MaterialTheme) {
        if !self.command_palette_open { return; }
        let mut open = self.command_palette_open;
        let mut run_action_id: Option<&'static str> = None;
        let mut open_recent: Option<String> = None;
        let gs = t.glass_style(theme::GlassKind::Popover);
        let window_frame = egui::Frame::new()
            .fill(gs.fill)
            .stroke(Stroke::new(1.0_f32, gs.stroke))
            .corner_radius(egui::CornerRadius::same(gs.radius))
            .shadow(shadow_from_spec(t.shadow_spec(theme::ShadowKind::Popover)))
            .inner_margin(egui::Margin::same(12));

        let palette_resp = egui::Window::new("Command Palette")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 80.0])
            .frame(window_frame)
            .show(ctx, |ui| {
                ui.set_min_width(560.0);
                ui.label(RichText::new("Quick actions and commands").small().color(t.on_surface_variant));
                let resp = ui.add(egui::TextEdit::singleline(&mut self.command_palette_query).desired_width(f32::INFINITY).hint_text("Type: open, save, find, theme, settings..."));
                if resp.changed() { self.command_palette_selected = 0; }
                resp.request_focus();

                let q = self.command_palette_query.trim().to_lowercase();
                let items: Vec<&CommandAction> = command_actions().iter().filter(|a| {
                    q.is_empty() || a.label.to_lowercase().contains(&q) || a.id.contains(&q) || a.detail.to_lowercase().contains(&q)
                }).collect();
                let max_show = 10usize;
                let shown = items.len().min(max_show);
                if self.command_palette_selected >= shown { self.command_palette_selected = shown.saturating_sub(1); }

                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);

                for (visible_idx, action) in items.iter().take(max_show).enumerate() {
                    let selected = visible_idx == self.command_palette_selected;
                    let label = format!("{}  -  {}", action.label, action.detail);
                    let btn = egui::Button::new(RichText::new(label).color(if selected { t.on_primary_container } else { t.on_surface }))
                        .fill(if selected { t.primary_container } else { Color32::TRANSPARENT })
                        .stroke(Stroke::new(1.0_f32, if selected { t.primary } else { Color32::TRANSPARENT }))
                        .corner_radius(egui::CornerRadius::same(8));
                    if ui.add(btn).clicked() { run_action_id = Some(action.id); }
                }
                if shown == 0 {
                    ui.label(RichText::new(if q.is_empty() { "No actions available." } else { "No matching action. Press Enter to run as command." }).small().color(t.on_surface_variant));
                }

                // Recent files section
                let show_recent = q.is_empty() || "recent".contains(&q) || "open".contains(&q) || q.contains("recent");
                if show_recent {
                    let recent: Vec<String> = self.settings.recent_files.iter().take(5).cloned().collect();
                    if !recent.is_empty() {
                        ui.add_space(8.0);
                        ui.label(RichText::new("Recent files").small().color(t.on_surface_variant));
                        for p in recent {
                            let name = PathBuf::from(&p).file_name().and_then(|s| s.to_str()).unwrap_or(p.as_str()).to_string();
                            if ui.small_button(format!("Open recent: {name}")).on_hover_text(p.as_str()).clicked() {
                                open_recent = Some(p);
                            }
                        }
                    }
                }

                let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                let down = ui.input(|i| i.key_pressed(egui::Key::ArrowDown));
                let up = ui.input(|i| i.key_pressed(egui::Key::ArrowUp));
                if down && shown > 0 { self.command_palette_selected = (self.command_palette_selected + 1) % shown; }
                if up && shown > 0 { self.command_palette_selected = if self.command_palette_selected == 0 { shown - 1 } else { self.command_palette_selected - 1 }; }
                if enter {
                    if let Some(action) = items.get(self.command_palette_selected) {
                        run_action_id = Some(action.id);
                    } else if !q.is_empty() {
                        let cmd = self.command_palette_query.clone();
                        self.execute_command(&cmd);
                        self.command_palette_open = false;
                        self.command_palette_query.clear();
                    }
                }
            });
        if let Some(inner) = &palette_resp {
            let rect = inner.response.rect;
            let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("palette_glass_sheen")));
            paint_glass_sheen(&painter, rect, t, gs.radius);
            // top accent
            let y = rect.min.y + 2.0;
            let accent = t.accent_gradient();
            painter.line_segment(
                [egui::pos2(rect.min.x + 18.0, y), egui::pos2(rect.max.x - 18.0, y)],
                Stroke::new(1.0_f32, theme::with_alpha(accent.sheen, if t.dark { 90 } else { 140 })),
            );
        }
        if !open { self.command_palette_open = false; }
        if let Some(id) = run_action_id {
            self.run_action(id);
            self.command_palette_open = false;
            self.command_palette_query.clear();
            self.command_palette_selected = 0;
        }
        if let Some(p) = open_recent {
            let pb = PathBuf::from(&p);
            if pb.exists() {
                self.open_path(pb);
                self.command_palette_open = false;
                self.command_palette_query.clear();
                self.command_palette_selected = 0;
            } else {
                self.settings.recent_files.retain(|x| x != &p);
                self.mark_settings_dirty();
                self.log(format!("Recent file missing (removed): {p}"));
            }
        }
    }
}

fn shadow_from_spec(spec: theme::ShadowSpec) -> egui::epaint::Shadow {
    egui::epaint::Shadow {
        offset: [0, spec.offset_y as i8],
        blur: spec.blur,
        spread: spec.spread,
        color: spec.color,
    }
}

fn glass_shadow(t: &theme::MaterialTheme, strong: bool) -> egui::epaint::Shadow {
    let kind = if strong { theme::ShadowKind::Popover } else { theme::ShadowKind::Panel };
    shadow_from_spec(t.shadow_spec(kind))
}

fn glass_frame(t: &theme::MaterialTheme, fill: Color32, radius: u8, strong_shadow: bool) -> egui::Frame {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, t.interactive_stroke(theme::InteractiveState::Rest)))
        .corner_radius(egui::CornerRadius::same(radius))
        .shadow(glass_shadow(t, strong_shadow))
}

/// Paint a subtle "liquid glass" sheen: top highlight gradient + top refraction line + soft inner edge.
fn paint_glass_sheen(painter: &egui::Painter, rect: egui::Rect, t: &theme::MaterialTheme, radius: u8) {
    if !rect.is_positive() { return; }
    let rounding = egui::CornerRadius::same(radius);
    let g = t.glass_gradient(theme::GlassKind::Panel);

    // Soft vertical gradient approximation: lighter at top, fading down.
    let top_h = (rect.height() * 0.55).max(1.0);
    let top_rect = egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, rect.min.y + top_h));
    painter.rect_filled(top_rect, rounding, g.top);

    // Narrow specular strip near the top edge for "liquid" feel.
    let strip_h = (rect.height() * 0.18).clamp(2.0, 14.0);
    let strip_rect = egui::Rect::from_min_max(
        egui::pos2(rect.min.x + 1.0, rect.min.y + 1.0),
        egui::pos2(rect.max.x - 1.0, rect.min.y + 1.0 + strip_h),
    );
    let strip_fill = theme::with_alpha(t.glass_sheen_top, if t.dark { 18 } else { 72 });
    painter.rect_filled(strip_rect, egui::CornerRadius::same(radius.saturating_sub(1)), strip_fill);

    // Top refraction line (brighter upper edge).
    let y = rect.min.y + 1.0;
    let x1 = rect.min.x + radius as f32 + 2.0;
    let x2 = rect.max.x - radius as f32 - 2.0;
    if x2 > x1 {
        painter.line_segment(
            [egui::pos2(x1, y), egui::pos2(x2, y)],
            Stroke::new(1.0_f32, theme::with_alpha(Color32::WHITE, if t.dark { 45 } else { 120 })),
        );
    }

    // Subtle inner border glow.
    let inner = rect.shrink(1.0);
    if inner.is_positive() {
        painter.rect_stroke(
            inner,
            egui::CornerRadius::same(radius.saturating_sub(1)),
            Stroke::new(1.0_f32, g.edge),
            egui::StrokeKind::Inside,
        );
    }

    // Soft bottom depth tint to reinforce layered glass.
    let bottom_h = (rect.height() * 0.22).clamp(2.0, 18.0);
    let bottom_rect = egui::Rect::from_min_max(
        egui::pos2(rect.min.x + 1.0, rect.max.y - bottom_h - 1.0),
        egui::pos2(rect.max.x - 1.0, rect.max.y - 1.0),
    );
    if bottom_rect.is_positive() {
        painter.rect_filled(
            bottom_rect,
            egui::CornerRadius::same(radius.saturating_sub(1)),
            theme::with_alpha(g.bottom, if t.dark { 26 } else { 20 }),
        );
    }
}

/// Draw a faint ambient "glow" behind a panel rectangle (simulated outer bloom).
fn paint_panel_glow(painter: &egui::Painter, rect: egui::Rect, t: &theme::MaterialTheme, radius: u8) {
    if !rect.is_positive() { return; }
    let glow = egui::Rect::from_min_max(
        egui::pos2(rect.min.x - 1.0, rect.min.y - 1.0),
        egui::pos2(rect.max.x + 1.0, rect.max.y + 2.0),
    );
    painter.rect_stroke(
        glow,
        egui::CornerRadius::same(radius.saturating_add(1)),
        Stroke::new(1.0_f32, t.inner_glow(false)),
        egui::StrokeKind::Outside,
    );
}

fn apply_material_style(ctx: &egui::Context, t: &theme::MaterialTheme, font_size: f32) {
    let mut style = (*ctx.style()).clone();
    style.visuals.dark_mode = t.dark;
    style.visuals.override_text_color = Some(t.on_surface);
    style.visuals.panel_fill = t.surface;
    style.visuals.window_fill = t.glass_fill(theme::GlassKind::Panel);
    style.visuals.window_stroke = Stroke::new(1.0_f32, t.interactive_stroke(theme::InteractiveState::Rest));
    style.visuals.extreme_bg_color = t.surface_container_low;
    style.visuals.faint_bg_color = t.surface_container;
    style.visuals.code_bg_color = t.surface_container_low;
    style.visuals.selection.bg_fill = t.state_selected;
    style.visuals.selection.stroke = Stroke::new(1.0_f32, t.focus_ring());
    style.visuals.hyperlink_color = t.primary;
    style.visuals.window_shadow = shadow_from_spec(t.shadow_spec(theme::ShadowKind::Modal));
    style.visuals.popup_shadow = shadow_from_spec(t.shadow_spec(theme::ShadowKind::Popover));

    style.visuals.widgets.noninteractive.bg_fill = t.glass_panel;
    style.visuals.widgets.noninteractive.weak_bg_fill = t.surface_container;
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, t.on_surface);
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, t.interactive_stroke(theme::InteractiveState::Rest));
    style.visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(12);

    style.visuals.widgets.inactive.bg_fill = t.glass;
    style.visuals.widgets.inactive.weak_bg_fill = t.glass;
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, t.on_surface);
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, t.interactive_stroke(theme::InteractiveState::Rest));
    style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(12);

    style.visuals.widgets.hovered.bg_fill = t.glass_panel_hover;
    style.visuals.widgets.hovered.weak_bg_fill = t.glass_panel_hover;
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, t.on_surface);
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, t.interactive_stroke(theme::InteractiveState::Hover));
    style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(12);

    style.visuals.widgets.active.bg_fill = t.glass_panel_active;
    style.visuals.widgets.active.weak_bg_fill = t.glass_panel_active;
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, t.on_primary_container);
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, t.interactive_stroke(theme::InteractiveState::Active));
    style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(12);

    style.visuals.widgets.open.bg_fill = t.glass_panel;
    style.visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, t.on_surface);
    style.visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, t.interactive_stroke(theme::InteractiveState::Focused));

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
    let accent = t.accent_gradient();
    let (fill, fg, stroke) = if primary {
        (t.primary_container, t.on_primary_container, accent.border)
    } else {
        (t.glass_fill(theme::GlassKind::Panel), t.on_surface, t.interactive_stroke(theme::InteractiveState::Rest))
    };
    let btn = egui::Button::new(RichText::new(text).color(fg))
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, stroke))
        .corner_radius(egui::CornerRadius::same(18));
    let resp = ui.add(btn);

    // Gloss overlay for a "liquid glass" button feel.
    let rect = resp.rect;
    if rect.is_positive() {
        let painter = ui.painter();
        let rounding = egui::CornerRadius::same(18);
        let top_h = (rect.height() * 0.52).max(1.0);
        let top = egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, rect.min.y + top_h));
        let top_alpha = if primary { if t.dark { 34 } else { 70 } } else { if t.dark { 16 } else { 55 } };
        let gloss = if primary { accent.sheen } else { t.glass_sheen_top };
        painter.rect_filled(top, rounding, theme::with_alpha(gloss, top_alpha));

        // Specular highlight strip
        let strip = egui::Rect::from_min_max(
            egui::pos2(rect.min.x + 8.0, rect.min.y + 1.0),
            egui::pos2(rect.max.x - 8.0, rect.min.y + (rect.height() * 0.28).max(2.0)),
        );
        if strip.is_positive() {
            painter.rect_filled(
                strip,
                egui::CornerRadius::same(12),
                theme::with_alpha(Color32::WHITE, if primary { if t.dark { 24 } else { 80 } } else { if t.dark { 10 } else { 45 } }),
            );
        }

        // Top refraction line
        let y = rect.min.y + 1.0;
        let (x1, x2) = (rect.min.x + 10.0, rect.max.x - 10.0);
        if x2 > x1 {
            painter.line_segment(
                [egui::pos2(x1, y), egui::pos2(x2, y)],
                Stroke::new(1.0_f32, theme::with_alpha(Color32::WHITE, if t.dark { 55 } else { 140 })),
            );
        }

        // Focus/hover glow
        if resp.hovered() || resp.has_focus() {
            let ring = if primary { t.focus_ring() } else { t.interactive_stroke(theme::InteractiveState::Focused) };
            painter.rect_stroke(
                rect.expand(1.0),
                egui::CornerRadius::same(19),
                Stroke::new(1.0_f32, ring),
                egui::StrokeKind::Outside,
            );
        }
    }

    resp
}
fn detect_language(path: &Path, content: &str) -> String {
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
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
    if trimmed.starts_with('{') || trimmed.starts_with('[') { return "JSON".into(); }
    if trimmed.starts_with("# ") || trimmed.contains("\n## ") { return "Markdown".into(); }
    if trimmed.contains("fn main()") || trimmed.contains("pub struct ") || trimmed.contains("use std::") { return "Rust".into(); }
    if trimmed.contains("<html") || trimmed.contains("<!DOCTYPE html") { return "HTML".into(); }
    if trimmed.contains("def ") && trimmed.contains(':') && trimmed.contains("\n") { return "Python".into(); }
    "Plain Text".into()
}

fn language_options() -> &'static [&'static str] {
    &["Plain Text", "Rust", "TOML", "JSON", "Markdown", "JavaScript", "TypeScript", "Python", "HTML", "CSS", "YAML", "XML", "SQL", "Bash", "C", "C++", "Java", "Go", "Lua"]
}

fn build_plain_text_job(text: &str, font_size: f32, color: Color32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    job.append(text, 0.0, egui::TextFormat { font_id: FontId::monospace(font_size), color, ..Default::default() });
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
            let mut fmt = egui::TextFormat { font_id: FontId::monospace(font_size), color, ..Default::default() };
            if style.font_style.contains(FontStyle::ITALIC) { fmt.italics = true; }
            if style.font_style.contains(FontStyle::UNDERLINE) { fmt.underline = Stroke::new(1.0_f32, color); }
            job.append(part, 0.0, fmt);
        }
    }

    if text.is_empty() {
        job.append("", 0.0, egui::TextFormat { font_id: FontId::monospace(font_size), color: fallback_color, ..Default::default() });
    }

    job
}

fn pick_syntect_theme(theme_set: &ThemeSet, dark: bool) -> &'static str {
    if dark {
        if theme_set.themes.contains_key("base16-ocean.dark") { "base16-ocean.dark" }
        else if theme_set.themes.contains_key("base16-eighties.dark") { "base16-eighties.dark" }
        else if theme_set.themes.contains_key("base16-mocha.dark") { "base16-mocha.dark" }
        else { "base16-ocean.dark" }
    } else if theme_set.themes.contains_key("InspiredGitHub") {
        "InspiredGitHub"
    } else if theme_set.themes.contains_key("Solarized (light)") {
        "Solarized (light)"
    } else {
        "InspiredGitHub"
    }
}

fn count_lines(text: &str) -> usize {
    if text.is_empty() { 1 } else { text.as_bytes().iter().filter(|&&b| b == b'\n').count() + 1 }
}

fn cursor_line_col(text: &str, char_index: usize) -> (usize, usize) {
    // Convert char index to byte index, then count newlines in the prefix.
    let byte_idx = char_to_byte_index(text, char_index);
    let prefix = &text.as_bytes()[..byte_idx.min(text.len())];
    let mut line = 1usize;
    let mut last_line_start = 0usize;
    for (i, &b) in prefix.iter().enumerate() {
        if b == b'\n' {
            line += 1;
            last_line_start = i + 1;
        }
    }
    let col = text[last_line_start..byte_idx].chars().count() + 1;
    (line, col)
}

fn byte_to_char_index(text: &str, byte_idx: usize) -> usize {
    let mut end = byte_idx.min(text.len());
    while end > 0 && !text.is_char_boundary(end) { end -= 1; }
    text[..end].chars().count()
}

fn char_to_byte_index(text: &str, char_idx: usize) -> usize {
    if char_idx == 0 { return 0; }
    for (count, (byte_i, _)) in text.char_indices().enumerate() {
        if count == char_idx { return byte_i; }
    }
    text.len()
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
        return (Settings::default(), format!("Ready. Settings will be created at {}", path.display()));
    }
    match fs::read_to_string(&path) {
        Ok(content) => match serde_json::from_str::<Settings>(&content) {
            Ok(settings) => (settings, format!("Settings loaded: {}", path.display())),
            Err(e) => (Settings::default(), format!("Settings parse error, using defaults: {e}")),
        },
        Err(e) => (Settings::default(), format!("Settings read error, using defaults: {e}")),
    }
}

fn save_settings(settings: &Settings) -> Result<PathBuf, String> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create settings dir {}: {e}", parent.display()))?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|e| format!("Serialize error: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Write error {}: {e}", path.display()))?;
    Ok(path)
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn now_human_timestamp() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    format!("unix:{secs}")
}

fn on_off(v: bool) -> &'static str { if v { "on" } else { "off" } }
