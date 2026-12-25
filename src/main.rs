mod theme;

use eframe::egui;
use egui::{Color32, FontId, RichText, Stroke, Vec2};
use rfd::FileDialog;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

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
        count_lines(&self.content)
    }
    #[allow(dead_code)]
    fn display_name(&self) -> String {
        if self.dirty {
            format!("● {}", self.title)
        } else {
            self.title.clone()
        }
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
enum RunStatus {
    Idle,
    Running,
    Success,
    Failed,
    Stopped,
}

#[derive(Debug, Clone)]
struct OutputLink {
    path: PathBuf,
    line: usize,
    col: usize,
}

#[derive(Debug, Clone)]
struct OutputLine {
    text: String,
    link: Option<OutputLink>,
}

#[derive(Debug)]
enum RunEvent {
    Line(String),
    Finished(Option<i32>),
    SpawnError(String),
}

struct RunTask {
    status: RunStatus,
    command: String,
    cwd: PathBuf,
    output: Vec<OutputLine>,
    exit_code: Option<i32>,
    started_at: Option<Instant>,
    finished_at: Option<Instant>,
    receiver: Option<mpsc::Receiver<RunEvent>>,
    child: Arc<Mutex<Option<std::process::Child>>>,
    cancel: Arc<AtomicBool>,
}

impl Default for RunTask {
    fn default() -> Self {
        Self {
            status: RunStatus::Idle,
            command: String::new(),
            cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            output: Vec::new(),
            exit_code: None,
            started_at: None,
            finished_at: None,
            receiver: None,
            child: Arc::new(Mutex::new(None)),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SidebarTab {
    Explorer,
    Search,
    Settings,
    Account,
}

#[derive(Debug, Clone)]
struct ProjectSearchResult {
    path: PathBuf,
    line: usize,
    snippet: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProjectSearchStatus {
    Idle,
    Searching,
    Done,
    Truncated,
}

struct ProjectSearchState {
    query: String,
    results: Vec<ProjectSearchResult>,
    status: ProjectSearchStatus,
    receiver: Option<mpsc::Receiver<ProjectSearchMessage>>,
    running: bool,
    searched_files: usize,
    matched_count: usize,
    last_query: String,
    last_error: Option<String>,
}

impl Default for ProjectSearchState {
    fn default() -> Self {
        Self {
            query: String::new(),
            results: Vec::new(),
            status: ProjectSearchStatus::Idle,
            receiver: None,
            running: false,
            searched_files: 0,
            matched_count: 0,
            last_query: String::new(),
            last_error: None,
        }
    }
}

enum ProjectSearchMessage {
    Result(ProjectSearchResult),
    Progress {
        searched_files: usize,
        matched_count: usize,
    },
    Done {
        searched_files: usize,
        matched_count: usize,
        truncated: bool,
    },
    Error(String),
}

#[derive(Debug, Clone)]
struct CommandAction {
    id: &'static str,
    label: &'static str,
    detail: &'static str,
}

fn command_actions() -> &'static [CommandAction] {
    &[
        CommandAction {
            id: "open",
            label: "Открыть файл",
            detail: "Ctrl+O",
        },
        CommandAction {
            id: "open_folder",
            label: "Открыть папку",
            detail: "Выбрать корень проводника",
        },
        CommandAction {
            id: "save",
            label: "Сохранить",
            detail: "Ctrl+S",
        },
        CommandAction {
            id: "save_as",
            label: "Сохранить как",
            detail: "Выбор пути",
        },
        CommandAction {
            id: "save_all",
            label: "Сохранить все",
            detail: "Сохранить все изменённые вкладки",
        },
        CommandAction {
            id: "new",
            label: "Новая вкладка",
            detail: "Ctrl+N",
        },
        CommandAction {
            id: "close_tab",
            label: "Закрыть вкладку",
            detail: "Ctrl+W",
        },
        CommandAction {
            id: "next_tab",
            label: "Следующая вкладка",
            detail: "Ctrl+Tab",
        },
        CommandAction {
            id: "prev_tab",
            label: "Предыдущая вкладка",
            detail: "Ctrl+Shift+Tab",
        },
        CommandAction {
            id: "find",
            label: "Найти в файле",
            detail: "Ctrl+F",
        },
        CommandAction {
            id: "search_project",
            label: "Поиск по проекту",
            detail: "Ctrl+Shift+F",
        },
        CommandAction {
            id: "build",
            label: "Собрать проект",
            detail: "cargo build в папке проекта",
        },
        CommandAction {
            id: "run",
            label: "Запустить проект",
            detail: "cargo run в папке проекта",
        },
        CommandAction {
            id: "stop_task",
            label: "Остановить задачу",
            detail: "Остановить текущую сборку/запуск",
        },
        CommandAction {
            id: "clear_output",
            label: "Очистить вывод",
            detail: "Очистить панель вывода сборки",
        },
        CommandAction {
            id: "toggle_sidebar",
            label: "Показать/скрыть боковую панель",
            detail: "Проводник / настройки / аккаунт",
        },
        CommandAction {
            id: "toggle_panel",
            label: "Показать/скрыть нижнюю панель",
            detail: "Терминал / проблемы / вывод",
        },
        CommandAction {
            id: "toggle_wrap",
            label: "Переключить перенос строк",
            detail: "Визуальный перенос длинных строк",
        },
        CommandAction {
            id: "toggle_theme",
            label: "Переключить тему",
            detail: "Светлая / тёмная",
        },
        CommandAction {
            id: "settings",
            label: "??????? ?????????",
            detail: "Ctrl+,",
        },
        CommandAction {
            id: "show_output",
            label: "???????? ?????",
            detail: "??????? ?????? ?????? ?? ??????? ???????",
        },
        CommandAction {
            id: "open_project_folder",
            label: "??????? ????? ???????",
            detail: "??????? ??????? ????? ??????? ? ???????",
        },
        CommandAction {
            id: "account",
            label: "??????? ???????",
            detail: "????????? ???????",
        },
        CommandAction {
            id: "explorer",
            label: "??????? ?????????",
            detail: "????? ???????",
        },
        CommandAction {
            id: "sync",
            label: "Синхронизировать аккаунт",
            detail: "Локальный заглушечный режим",
        },
        CommandAction {
            id: "shortcuts",
            label: "??????? ???????",
            detail: "???????? ?????? ????????? ??????",
        },
        CommandAction {
            id: "clear_recent",
            label: "Очистить недавние файлы",
            detail: "Удалить список недавних",
        },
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
    show_shortcuts: bool,
    find_open: bool,
    find_query: String,
    find_match_index: usize,
    find_matches: Vec<usize>,
    find_jump: Option<usize>,
    find_focus_next: bool,
    action_log: Vec<String>,
    pending_close_tab: Option<usize>,
    run_task: RunTask,
    project_search: ProjectSearchState,
    // Git branch (cached, non-blocking)
    git_branch: Option<String>,
    git_branch_rx: Option<mpsc::Receiver<Option<String>>>,
    git_branch_last_poll: Option<Instant>,
    git_branch_pending: bool,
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
            command_hint: String::from("Подсказка: Ctrl+P палитра, Ctrl+F поиск, build/run — сборка и запуск, help — команды"),
            settings_dirty: false,
            last_settings_save_ms: now_ms(),
            explorer_entries: Vec::new(),
            explorer_last_refresh: None,
            explorer_dir: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            style_key: None,
            command_palette_open: false,
            command_palette_query: String::new(),
            command_palette_selected: 0,
            show_shortcuts: false,
            find_open: false,
            find_query: String::new(),
            find_match_index: 0,
            find_matches: Vec::new(),
            find_jump: None,
            find_focus_next: false,
            action_log: Vec::new(),
            pending_close_tab: None,
            run_task: RunTask::default(),
            project_search: ProjectSearchState::default(),
            git_branch: None,
            git_branch_rx: None,
            git_branch_last_poll: None,
            git_branch_pending: false,
        };
        app.run_task.cwd = app.explorer_dir.clone();
        app.schedule_git_branch_refresh();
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
        if app.active_tab >= app.tabs.len() {
            app.active_tab = 0;
        }
        app
    }

    fn theme(&self) -> &theme::MaterialTheme {
        &self.cached_theme
    }

    fn refresh_theme(&mut self) {
        if self.cached_theme_seed != self.settings.seed_color
            || self.cached_theme_dark != self.settings.dark_mode
        {
            self.cached_theme =
                theme::MaterialTheme::from_seed(self.settings.seed_color, self.settings.dark_mode);
            self.cached_theme_seed = self.settings.seed_color;
            self.cached_theme_dark = self.settings.dark_mode;
        }
    }

    fn active_tab(&self) -> Option<&EditorTab> {
        self.tabs.get(self.active_tab)
    }

    fn log(&mut self, msg: impl Into<String>) {
        let msg = msg.into();
        if msg.is_empty() {
            return;
        }
        self.status = msg.clone();
        self.action_log
            .push(format!("[{}] {}", now_human_timestamp(), msg));
        if self.action_log.len() > MAX_LOG_LINES {
            let drop_n = self.action_log.len() - MAX_LOG_LINES;
            self.action_log.drain(0..drop_n);
        }
    }

    fn mark_settings_dirty(&mut self) {
        self.settings_dirty = true;
    }

    fn persist_settings(&mut self, force: bool) {
        let now = now_ms();
        if !self.settings_dirty && !force {
            return;
        }
        if !force && now.saturating_sub(self.last_settings_save_ms) < SETTINGS_SAVE_DEBOUNCE_MS {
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
            self.git_branch_last_poll = None;
            self.git_branch = None;
            self.schedule_git_branch_refresh();
            self.log(format!("Папка: {}", self.explorer_dir.display()));
        }
    }

    fn open_path(&mut self, path: PathBuf) {
        if path.is_dir() {
            self.explorer_dir = path;
            self.refresh_explorer(true);
            self.sidebar_tab = SidebarTab::Explorer;
            self.settings.show_sidebar = true;
            self.git_branch_last_poll = None;
            self.git_branch = None;
            self.schedule_git_branch_refresh();
            self.log(format!("Папка: {}", self.explorer_dir.display()));
            return;
        }
        if let Some((idx, _)) = self
            .tabs
            .iter()
            .enumerate()
            .find(|(_, t)| t.path.as_ref() == Some(&path))
        {
            self.pending_close_tab = None;
            self.active_tab = idx;
            self.invalidate_find();
            if self.find_open {
                self.recompute_find_matches();
            }
            self.log(format!("Файл уже открыт: {}", path.display()));
            return;
        }
        match EditorTab::from_path(path.clone()) {
            Ok(tab) => {
                self.push_recent_file(&path);
                self.tabs.push(tab);
                self.active_tab = self.tabs.len() - 1;
                self.pending_close_tab = None;
                self.invalidate_find();
                if self.find_open {
                    self.recompute_find_matches();
                }
                self.log(format!("Открыт файл: {}", path.display()));
            }
            Err(e) => self.log(format!("Ошибка открытия: {e}")),
        }
    }

    fn save_active(&mut self) -> bool {
        let Some(tab_index) = self.tabs.get(self.active_tab).map(|_| self.active_tab) else {
            return false;
        };
        let (path, content) = {
            let tab = &self.tabs[tab_index];
            (tab.path.clone(), tab.content.clone())
        };
        let path = if let Some(p) = path {
            p
        } else {
            let Some(tab) = self.tabs.get(tab_index) else {
                return false;
            };
            let Some(p) = FileDialog::new().set_file_name(&tab.title).save_file() else {
                self.status = "Сохранение отменено.".to_string();
                return false;
            };
            p
        };
        self.write_tab_to_path(tab_index, path, content)
    }

    fn save_active_as(&mut self) -> bool {
        let Some(tab_index) = self.tabs.get(self.active_tab).map(|_| self.active_tab) else {
            return false;
        };
        let (default_name, content) = {
            let tab = &self.tabs[tab_index];
            (tab.title.clone(), tab.content.clone())
        };
        let Some(path) = FileDialog::new().set_file_name(&default_name).save_file() else {
            self.status = "Сохранение отменено.".to_string();
            return false;
        };
        self.write_tab_to_path(tab_index, path, content)
    }

    fn save_tab_by_index(&mut self, tab_index: usize) -> bool {
        let Some(tab) = self.tabs.get(tab_index) else {
            return false;
        };
        let (path, content, title) = (tab.path.clone(), tab.content.clone(), tab.title.clone());
        let path = if let Some(p) = path {
            p
        } else {
            let Some(p) = FileDialog::new().set_file_name(&title).save_file() else {
                self.status = "Сохранение отменено.".to_string();
                return false;
            };
            p
        };
        let was_active = self.active_tab;
        self.active_tab = tab_index;
        let ok = self.write_tab_to_path(tab_index, path, content);
        // keep selection on the tab the user was dealing with (close flow may remove it)
        if self.tabs.get(was_active).is_some() {
            self.active_tab = was_active;
        }
        ok
    }

    fn save_all_dirty(&mut self) {
        let dirty_indices: Vec<usize> = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(_, t)| t.dirty)
            .map(|(i, _)| i)
            .collect();
        if dirty_indices.is_empty() {
            self.log("Нет несохранённых изменений");
            return;
        }
        let mut saved = 0usize;
        let mut failed = 0usize;
        for idx in dirty_indices {
            if self.tabs.get(idx).map(|t| t.dirty).unwrap_or(false) {
                if self.save_tab_by_index(idx) {
                    saved += 1;
                } else {
                    failed += 1;
                }
            }
        }
        if failed == 0 {
            self.log(format!("Сохранено файлов: {saved}"));
        } else {
            self.log(format!("Сохранено: {saved}, ошибок: {failed}"));
        }
    }

    fn write_tab_to_path(&mut self, tab_index: usize, path: PathBuf, content: String) -> bool {
        // Atomic save: write to a temp file next to target, then rename.
        let tmp_path = path.with_extension(format!(
            "{}tmp-coreide",
            path.extension()
                .and_then(|s| s.to_str())
                .map(|s| format!("{s}."))
                .unwrap_or_default()
        ));
        let write_result = fs::write(&tmp_path, &content)
            .and_then(|_| {
                // On Windows rename fails if target exists; remove target then rename.
                if path.exists() {
                    // Best-effort: keep old file if rename fails by writing directly as fallback.
                    fs::remove_file(&path)?;
                }
                fs::rename(&tmp_path, &path)
            })
            .or_else(|_| {
                // Fallback: direct write (e.g. some FS/permission edge cases)
                let _ = fs::remove_file(&tmp_path);
                fs::write(&path, &content)
            });

        match write_result {
            Ok(_) => {
                let detected = detect_language(&path, &content);
                if let Some(tab) = self.tabs.get_mut(tab_index) {
                    tab.dirty = false;
                    tab.path = Some(path.clone());
                    tab.title = path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("без имени")
                        .to_string();
                    if self.settings.auto_detect_language || tab.language == "Plain Text" {
                        tab.language = detected;
                    }
                }
                self.pending_close_tab = None;
                self.push_recent_file(&path);
                self.refresh_explorer(false);
                self.log(format!("Сохранено: {}", path.display()));
                true
            }
            Err(e) => {
                self.log(format!("Ошибка сохранения: {e}"));
                false
            }
        }
    }

    fn new_tab(&mut self) {
        self.new_file_counter += 1;
        self.tabs.push(EditorTab::untitled(self.new_file_counter));
        self.active_tab = self.tabs.len() - 1;
        self.pending_close_tab = None;
        self.invalidate_find();
        if self.find_open {
            self.recompute_find_matches();
        }
        self.log("Создана новая вкладка");
    }

    fn close_tab(&mut self, idx: usize) {
        if idx >= self.tabs.len() {
            return;
        }
        let (title, dirty) = {
            let tab = &self.tabs[idx];
            (tab.title.clone(), tab.dirty)
        };
        if dirty && self.pending_close_tab != Some(idx) {
            self.pending_close_tab = Some(idx);
            self.status =
                format!("Вкладка «{title}» изменена. Сохраните или закройте без сохранения.");
            return;
        }
        self.pending_close_tab = None;

        if self.tabs.len() <= 1 {
            // ????????? ??????? ????????? ? ?????????? ?????????????? ?????.
            self.tabs.clear();
            self.active_tab = 0;
            self.pending_close_tab = None;
            self.invalidate_find();
            if self.find_open {
                self.recompute_find_matches();
            }
            self.log(format!(
                "??????? <{title}> ???????. ???????? ???? ??? ???????? ?????."
            ));
            return;
        }

        self.tabs.remove(idx);
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        } else if self.active_tab > idx {
            self.active_tab -= 1;
        }
        self.invalidate_find();
        if self.find_open {
            self.recompute_find_matches();
        }
        self.log(format!("Закрыта вкладка: {title}"));
    }

    fn discard_pending_close(&mut self) {
        if let Some(idx) = self.pending_close_tab {
            // Force close by clearing dirty guard: temporarily mark as confirmed by calling close path.
            if let Some(tab) = self.tabs.get_mut(idx) {
                tab.dirty = false;
            }
            let idx2 = idx.min(self.tabs.len().saturating_sub(1));
            self.pending_close_tab = None;
            self.close_tab(idx2);
        }
    }

    fn save_and_close_pending(&mut self) {
        let Some(idx) = self.pending_close_tab else {
            return;
        };
        if idx >= self.tabs.len() {
            self.pending_close_tab = None;
            return;
        }
        if self.save_tab_by_index(idx) {
            // saved successfully, now close (no longer dirty)
            let idx2 = idx.min(self.tabs.len().saturating_sub(1));
            self.pending_close_tab = None;
            if self.tabs.get(idx2).map(|t| !t.dirty).unwrap_or(false) {
                self.close_tab(idx2);
            }
        }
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
            if self.find_open {
                self.recompute_find_matches();
            }
        }
    }

    fn prev_tab(&mut self) {
        if !self.tabs.is_empty() {
            self.pending_close_tab = None;
            self.active_tab = if self.active_tab == 0 {
                self.tabs.len() - 1
            } else {
                self.active_tab - 1
            };
            self.invalidate_find();
            if self.find_open {
                self.recompute_find_matches();
            }
        }
    }

    fn toggle_theme(&mut self) {
        self.settings.dark_mode = !self.settings.dark_mode;
        self.refresh_theme();
        self.mark_settings_dirty();
        self.log(format!(
            "Тема: {}",
            if self.settings.dark_mode {
                "тёмная"
            } else {
                "светлая"
            }
        ));
    }

    fn sync_account_stub(&mut self) {
        if !self.settings.account.signed_in {
            self.settings.account.status = "Вход не выполнен.".to_string();
            self.log("Синхронизация недоступна: сначала войдите в аккаунт");
            return;
        }
        self.settings.account.last_sync = now_human_timestamp();
        self.settings.account.status = "Синхронизировано (локальный режим).".to_string();
        self.mark_settings_dirty();
        self.log("Синхронизация завершена (локальный режим)");
    }

    fn schedule_git_branch_refresh(&mut self) {
        if self.git_branch_pending {
            return;
        }
        let cwd = self.explorer_dir.clone();
        let (tx, rx) = mpsc::channel::<Option<String>>();
        self.git_branch_rx = Some(rx);
        self.git_branch_pending = true;
        self.git_branch_last_poll = Some(Instant::now());
        thread::spawn(move || {
            let result = (|| {
                let mut cmd = Command::new("git");
                cmd.arg("rev-parse")
                    .arg("--abbrev-ref")
                    .arg("HEAD")
                    .current_dir(&cwd)
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null());
                #[cfg(windows)]
                cmd.creation_flags(CREATE_NO_WINDOW);
                let out = cmd.output().ok()?;
                if !out.status.success() {
                    return None;
                }
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if s.is_empty() {
                    None
                } else {
                    Some(s)
                }
            })();
            let _ = tx.send(result);
        });
    }

    fn poll_git_branch(&mut self) {
        let mut received = false;
        if let Some(rx) = &self.git_branch_rx {
            match rx.try_recv() {
                Ok(branch) => {
                    self.git_branch = branch;
                    received = true;
                }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => {
                    received = true;
                    // keep previous value
                }
            }
        }
        if received {
            self.git_branch_rx = None;
            self.git_branch_pending = false;
        }

        let should_refresh = match self.git_branch_last_poll {
            None => true,
            Some(t) => t.elapsed() >= Duration::from_secs(5),
        };
        if should_refresh {
            self.schedule_git_branch_refresh();
        }
    }

    fn parse_output_link(line: &str, cwd: &Path) -> Option<OutputLink> {
        // Matches common rustc/cargo forms:
        //  --> src/main.rs:10:5
        // src/main.rs:10:5: error...
        let trimmed = line.trim();
        let candidates = [
            trimmed,
            trimmed.strip_prefix("-->").unwrap_or(trimmed).trim(),
        ];
        for cand in candidates {
            if let Some(link) = Self::parse_path_line_col(cand, cwd) {
                return Some(link);
            }
        }
        None
    }

    fn parse_path_line_col(s: &str, cwd: &Path) -> Option<OutputLink> {
        // scan for pattern <path>:<line>:<col>
        // path may contain ':'? on windows drive letters; handle basic case
        let bytes = s.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            // find a colon followed by digits
            if bytes[i] == b':' {
                // try parse line:col after this colon
                let rest = &s[i + 1..];
                let mut parts = rest.splitn(3, ':');
                let line_s = parts.next().unwrap_or("");
                let col_s = parts.next().unwrap_or("");
                if !line_s.is_empty() && line_s.chars().all(|c| c.is_ascii_digit()) {
                    let col_ok = !col_s.is_empty()
                        && col_s.chars().take_while(|c| c.is_ascii_digit()).count() > 0;
                    if col_ok {
                        let line_n: usize = line_s.parse().ok()?;
                        let col_n: usize = col_s
                            .chars()
                            .take_while(|c| c.is_ascii_digit())
                            .collect::<String>()
                            .parse()
                            .ok()?;
                        if line_n == 0 {
                            i += 1;
                            continue;
                        }
                        let path_str = s[..i].trim();
                        let path_str = path_str.trim_start_matches("-->").trim();
                        let path_str = path_str
                            .trim_matches(|c: char| c == '"' || c == '\'' || c == '(' || c == ')');
                        if path_str.is_empty() {
                            i += 1;
                            continue;
                        }
                        // ignore obvious non-path prefixes like "error"
                        if path_str.eq_ignore_ascii_case("error")
                            || path_str.eq_ignore_ascii_case("warning")
                            || path_str.eq_ignore_ascii_case("note")
                            || path_str.eq_ignore_ascii_case("help")
                        {
                            i += 1;
                            continue;
                        }
                        let mut p = PathBuf::from(path_str);
                        if p.is_relative() {
                            p = cwd.join(&p);
                        }
                        // Basic sanity: must have extension or exist-like segment
                        let has_ext = p.extension().is_some();
                        let looks_like_path =
                            has_ext || path_str.contains('/') || path_str.contains('\\');
                        if looks_like_path {
                            return Some(OutputLink {
                                path: p,
                                line: line_n,
                                col: col_n.max(1),
                            });
                        }
                    }
                }
            }
            i += 1;
        }
        None
    }

    fn push_run_output(&mut self, text: String) {
        let link = Self::parse_output_link(&text, &self.run_task.cwd);
        self.run_task.output.push(OutputLine { text, link });
        if self.run_task.output.len() > 5000 {
            let drop_n = self.run_task.output.len() - 5000;
            self.run_task.output.drain(0..drop_n);
        }
    }

    fn poll_run_task(&mut self) {
        let mut events: Vec<RunEvent> = Vec::new();
        if let Some(rx) = &self.run_task.receiver {
            while let Ok(ev) = rx.try_recv() {
                events.push(ev);
            }
        }
        if events.is_empty() {
            return;
        }
        let mut finished = false;
        for ev in events {
            match ev {
                RunEvent::Line(line) => {
                    self.push_run_output(line);
                }
                RunEvent::SpawnError(msg) => {
                    self.push_run_output(format!("[ошибка запуска] {msg}"));
                    self.run_task.status = RunStatus::Failed;
                    self.run_task.exit_code = None;
                    self.run_task.finished_at = Some(Instant::now());
                    self.status = "Не удалось запустить команду".to_string();
                    self.log("Ошибка запуска задачи");
                    finished = true;
                }
                RunEvent::Finished(code) => {
                    self.run_task.exit_code = code;
                    self.run_task.finished_at = Some(Instant::now());
                    let was_cancelled = self.run_task.cancel.load(Ordering::SeqCst);
                    if was_cancelled {
                        self.run_task.status = RunStatus::Stopped;
                        self.push_run_output("[процесс остановлен]".to_string());
                        self.status = "Задача остановлена".to_string();
                        self.log("Задача остановлена");
                    } else if code == Some(0) {
                        self.run_task.status = RunStatus::Success;
                        self.push_run_output("[завершено: код 0]".to_string());
                        self.status = "Сборка/запуск завершены успешно".to_string();
                        self.log("Задача завершена успешно (код 0)");
                    } else {
                        self.run_task.status = RunStatus::Failed;
                        let code_text = code
                            .map(|c| c.to_string())
                            .unwrap_or_else(|| "?".to_string());
                        self.push_run_output(format!("[завершено с ошибкой: код {code_text}]"));
                        self.status = format!("Задача завершилась с ошибкой (код {code_text})");
                        self.log(format!("Задача завершилась с ошибкой (код {code_text})"));
                    }
                    finished = true;
                }
            }
        }
        if finished {
            self.run_task.receiver = None;
            if let Ok(mut guard) = self.run_task.child.lock() {
                *guard = None;
            }
        }
    }

    fn start_run_task(&mut self, program: &str, args: &[&str], label: &str) {
        if matches!(self.run_task.status, RunStatus::Running) {
            self.log("Задача уже выполняется. Сначала остановите её.");
            self.status = "Задача уже выполняется".to_string();
            return;
        }
        let cwd = if self.explorer_dir.exists() {
            self.explorer_dir.clone()
        } else {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        };
        self.run_task.status = RunStatus::Running;
        self.run_task.command = if args.is_empty() {
            program.to_string()
        } else {
            format!("{} {}", program, args.join(" "))
        };
        self.run_task.cwd = cwd.clone();
        self.run_task.output.clear();
        self.run_task.exit_code = None;
        self.run_task.started_at = Some(Instant::now());
        self.run_task.finished_at = None;
        self.run_task.cancel = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel::<RunEvent>();
        self.run_task.receiver = Some(rx);
        self.run_task.child = Arc::new(Mutex::new(None));

        let child_slot = Arc::clone(&self.run_task.child);
        let cancel = Arc::clone(&self.run_task.cancel);
        let program = program.to_string();
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let label = label.to_string();

        self.bottom_tab = BottomTab::Output;
        self.settings.show_bottom_panel = true;
        self.push_run_output(format!("> {}", self.run_task.command));
        self.push_run_output(format!("[папка] {}", cwd.display()));
        self.log(format!("Запуск: {label}"));
        self.status = format!("Выполняется: {label}");

        thread::spawn(move || {
            let mut cmd = Command::new(&program);
            cmd.args(&args)
                .current_dir(&cwd)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            #[cfg(windows)]
            {
                cmd.creation_flags(CREATE_NO_WINDOW);
            }
            let mut child = match cmd.spawn() {
                Ok(c) => c,
                Err(e) => {
                    let msg = if e.kind() == std::io::ErrorKind::NotFound {
                        format!("Команда '{}' не найдена. Установите Cargo/Rust и убедитесь, что она доступна в PATH.", program)
                    } else {
                        format!("Не удалось запустить '{}': {}", program, e)
                    };
                    let _ = tx.send(RunEvent::SpawnError(msg));
                    return;
                }
            };

            let stdout = child.stdout.take();
            let stderr = child.stderr.take();
            if let Ok(mut guard) = child_slot.lock() {
                *guard = Some(child);
            }

            let tx_out = tx.clone();
            let handle_out = stdout.map(|out| {
                thread::spawn(move || {
                    let reader = BufReader::new(out);
                    for line in reader.lines() {
                        match line {
                            Ok(l) => {
                                let _ = tx_out.send(RunEvent::Line(l));
                            }
                            Err(_) => break,
                        }
                    }
                })
            });
            let tx_err = tx.clone();
            let handle_err = stderr.map(|err| {
                thread::spawn(move || {
                    let reader = BufReader::new(err);
                    for line in reader.lines() {
                        match line {
                            Ok(l) => {
                                let _ = tx_err.send(RunEvent::Line(l));
                            }
                            Err(_) => break,
                        }
                    }
                })
            });

            // wait loop
            let code = loop {
                let mut done: Option<Option<i32>> = None;
                if let Ok(mut guard) = child_slot.lock() {
                    if let Some(child) = guard.as_mut() {
                        match child.try_wait() {
                            Ok(Some(status)) => {
                                done = Some(status.code());
                            }
                            Ok(None) => {}
                            Err(_) => {
                                done = Some(None);
                            }
                        }
                    } else {
                        done = Some(None);
                    }
                }
                if let Some(c) = done {
                    break c;
                }
                if cancel.load(Ordering::SeqCst) {
                    if let Ok(mut guard) = child_slot.lock() {
                        if let Some(child) = guard.as_mut() {
                            let _ = child.kill();
                        }
                    }
                }
                thread::sleep(Duration::from_millis(30));
            };

            if let Some(h) = handle_out {
                let _ = h.join();
            }
            if let Some(h) = handle_err {
                let _ = h.join();
            }
            let _ = tx.send(RunEvent::Finished(code));
        });
    }

    fn stop_run_task(&mut self) {
        if !matches!(self.run_task.status, RunStatus::Running) {
            self.log("Нет выполняющейся задачи");
            return;
        }
        self.run_task.cancel.store(true, Ordering::SeqCst);
        if let Ok(mut guard) = self.run_task.child.lock() {
            if let Some(child) = guard.as_mut() {
                let _ = child.kill();
            }
        }
        self.log("Запрошена остановка задачи...");
        self.status = "Остановка задачи...".to_string();
    }

    fn clear_run_output(&mut self) {
        self.run_task.output.clear();
        self.run_task.exit_code = None;
        if !matches!(self.run_task.status, RunStatus::Running) {
            self.run_task.status = RunStatus::Idle;
        }
        self.log("Вывод очищен");
    }

    fn goto_file_line(&mut self, path: PathBuf, line: usize, col: usize) {
        // Open file if needed
        let target = if path.is_absolute() {
            path
        } else {
            self.run_task.cwd.join(&path)
        };
        if !target.exists() {
            self.log(format!("Файл не найден: {}", target.display()));
            return;
        }
        let already_open = self
            .tabs
            .iter()
            .position(|t| t.path.as_ref() == Some(&target));
        if let Some(idx) = already_open {
            self.active_tab = idx;
        } else {
            match EditorTab::from_path(target.clone()) {
                Ok(tab) => {
                    self.tabs.push(tab);
                    self.active_tab = self.tabs.len() - 1;
                }
                Err(e) => {
                    self.log(format!("Не удалось открыть файл {}: {e}", target.display()));
                    return;
                }
            }
        }
        // set cursor to line/col
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            let char_idx = char_index_from_line_col(&tab.content, line.max(1), col.max(1));
            tab.cursor_line = line.max(1);
            tab.cursor_col = col.max(1);
            self.find_jump = Some(char_idx);
            self.status = format!("Переход: {}:{}:{}", target.display(), line, col);
        }
    }

    fn run_build(&mut self) {
        self.start_run_task("cargo", &["build"], "Сборка (cargo build)");
    }

    fn run_project(&mut self) {
        self.start_run_task("cargo", &["run"], "Запуск (cargo run)");
    }

    fn execute_command(&mut self, raw: &str) {
        let cmd = raw.trim();
        if cmd.is_empty() {
            return;
        }
        let lower = cmd.to_lowercase();
        match lower.as_str() {
            "help" | "?" => {
                self.log("Команды: open, open folder, save, save as, new, close, next, prev, find, search project, build, run, stop, clear output, settings, account, explorer, theme dark/light, font +/-, wrap, sidebar, panel, sync, clear recent");
            }
            "settings" => {
                self.sidebar_tab = SidebarTab::Settings;
                self.settings.show_sidebar = true;
                self.log("Открыты настройки");
            }
            "account" => {
                self.sidebar_tab = SidebarTab::Account;
                self.settings.show_sidebar = true;
                self.log("Открыт аккаунт");
            }
            "explorer" => {
                self.sidebar_tab = SidebarTab::Explorer;
                self.settings.show_sidebar = true;
                self.log("Открыт проводник");
            }
            "new" => self.new_tab(),
            "open" => self.open_file_dialog(),
            "open folder" | "folder" => self.open_folder_dialog(),
            "save" => {
                self.save_active();
            }
            "save as" | "saveas" => {
                self.save_active_as();
            }
            "save all" | "saveall" => self.save_all_dirty(),
            "close" | "close tab" => self.close_active_tab(),
            "next" | "next tab" => self.next_tab(),
            "prev" | "previous" | "prev tab" => self.prev_tab(),
            "find" => {
                self.find_open = true;
                self.find_focus_next = true;
                self.recompute_find_matches();
                self.log("Открыта панель поиска");
            }
            "search project" | "project search" | "search" | "grep" | "global search" => {
                self.open_project_search();
            }
            "build" | "cargo build" => self.run_build(),
            "run" | "cargo run" => self.run_project(),
            "stop" | "cancel" | "stop task" => self.stop_run_task(),
            "clear output" | "clear" => self.clear_run_output(),
            "theme dark" | "dark" => {
                self.settings.dark_mode = true;
                self.refresh_theme();
                self.mark_settings_dirty();
                self.log("Тема: тёмная");
            }
            "theme light" | "light" => {
                self.settings.dark_mode = false;
                self.refresh_theme();
                self.mark_settings_dirty();
                self.log("Тема: светлая");
            }
            "theme" | "toggle theme" => self.toggle_theme(),
            "font +" | "font+" | "zoom in" => {
                self.settings.font_size = (self.settings.font_size + 1.0).min(28.0);
                self.mark_settings_dirty();
                self.log(format!("Размер шрифта: {}", self.settings.font_size as i32));
            }
            "font -" | "font-" | "zoom out" => {
                self.settings.font_size = (self.settings.font_size - 1.0).max(10.0);
                self.mark_settings_dirty();
                self.log(format!("Размер шрифта: {}", self.settings.font_size as i32));
            }
            "wrap" => {
                self.settings.word_wrap = !self.settings.word_wrap;
                self.mark_settings_dirty();
                self.log(format!(
                    "Перенос строк: {}",
                    on_off(self.settings.word_wrap)
                ));
            }
            "sidebar" => {
                self.settings.show_sidebar = !self.settings.show_sidebar;
                self.mark_settings_dirty();
                self.log(format!(
                    "Боковая панель: {}",
                    on_off(self.settings.show_sidebar)
                ));
            }
            "panel" => {
                self.settings.show_bottom_panel = !self.settings.show_bottom_panel;
                self.mark_settings_dirty();
                self.log(format!(
                    "Нижняя панель: {}",
                    on_off(self.settings.show_bottom_panel)
                ));
            }
            "sync" => self.sync_account_stub(),
            "clear recent" => {
                self.settings.recent_files.clear();
                self.mark_settings_dirty();
                self.log("Список недавних файлов очищен");
            }
            _ => {
                // quick open by path
                let pb = PathBuf::from(cmd);
                if pb.exists() && pb.is_file() {
                    self.open_path(pb);
                } else {
                    self.log(format!("Неизвестная команда: {cmd}"));
                    self.command_hint =
                        "Введите 'help' для списка команд. Ctrl+P открывает палитру.".into();
                }
            }
        }
    }

    fn run_action(&mut self, action_id: &str) {
        match action_id {
            "open" => self.open_file_dialog(),
            "open_folder" => self.open_folder_dialog(),
            "save" => {
                self.save_active();
            }
            "save_as" => {
                self.save_active_as();
            }
            "save_all" => {
                self.save_all_dirty();
            }
            "new" => self.new_tab(),
            "close_tab" => self.close_active_tab(),
            "next_tab" => self.next_tab(),
            "prev_tab" => self.prev_tab(),
            "find" => {
                self.find_open = true;
                self.find_focus_next = true;
                self.recompute_find_matches();
            }
            "search_project" => {
                self.open_project_search();
            }
            "build" => self.run_build(),
            "run" => self.run_project(),
            "stop_task" => self.stop_run_task(),
            "clear_output" => self.clear_run_output(),
            "toggle_sidebar" => {
                self.settings.show_sidebar = !self.settings.show_sidebar;
                self.mark_settings_dirty();
                self.log(format!("Sidebar: {}", on_off(self.settings.show_sidebar)));
            }
            "toggle_panel" => {
                self.settings.show_bottom_panel = !self.settings.show_bottom_panel;
                self.mark_settings_dirty();
                self.log(format!(
                    "Bottom panel: {}",
                    on_off(self.settings.show_bottom_panel)
                ));
            }
            "toggle_wrap" => {
                self.settings.word_wrap = !self.settings.word_wrap;
                self.mark_settings_dirty();
                self.log(format!("Word wrap: {}", on_off(self.settings.word_wrap)));
            }
            "toggle_theme" => self.toggle_theme(),
            "settings" => {
                self.sidebar_tab = SidebarTab::Settings;
                self.settings.show_sidebar = true;
            }
            "show_output" => {
                self.settings.show_bottom_panel = true;
                self.bottom_tab = BottomTab::Output;
                self.status = "??????? ?????? ???????".to_string();
            }
            "open_project_folder" => {
                let dir = if self.explorer_dir.exists() {
                    self.explorer_dir.clone()
                } else if let Some(p) = self
                    .active_tab()
                    .and_then(|t| t.path.as_ref())
                    .and_then(|p| p.parent().map(|pp| pp.to_path_buf()))
                {
                    p
                } else {
                    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
                };
                if dir.exists() {
                    #[cfg(windows)]
                    {
                        let _ = std::process::Command::new("explorer").arg(&dir).spawn();
                    }
                    #[cfg(not(windows))]
                    {
                        let _ = std::process::Command::new("xdg-open").arg(&dir).spawn();
                    }
                    self.log(format!("??????? ????? ???????: {}", dir.display()));
                    self.status = "????? ??????? ??????? ? ???????".to_string();
                } else {
                    self.status = "????? ??????? ?? ???????".to_string();
                }
            }
            "shortcuts" => {
                self.show_shortcuts = true;
            }
            "account" => {
                self.sidebar_tab = SidebarTab::Account;
                self.settings.show_sidebar = true;
            }
            "explorer" => {
                self.sidebar_tab = SidebarTab::Explorer;
                self.settings.show_sidebar = true;
            }
            "sync" => self.sync_account_stub(),
            "clear_recent" => {
                self.settings.recent_files.clear();
                self.mark_settings_dirty();
                self.log("Recent files cleared");
            }
            _ => {}
        }
    }

    fn invalidate_find(&mut self) {
        self.find_matches.clear();
        self.find_match_index = 0;
    }

    fn recompute_find_matches(&mut self) {
        self.invalidate_find();
        if self.find_query.is_empty() {
            return;
        }
        let Some(tab) = self.active_tab() else {
            return;
        };
        let hay = tab.content.to_lowercase();
        let needle = self.find_query.to_lowercase();
        if needle.is_empty() {
            return;
        }
        let mut start = 0usize;
        while let Some(pos) = hay[start..].find(&needle) {
            let abs = start + pos;
            self.find_matches.push(abs);
            start = abs + needle.len().max(1);
            if self.find_matches.len() > 5000 {
                break;
            }
        }
        if self.find_match_index >= self.find_matches.len() {
            self.find_match_index = 0;
        }
    }

    fn jump_find(&mut self, forward: bool) {
        if self.find_matches.is_empty() {
            self.recompute_find_matches();
        }
        if self.find_matches.is_empty() {
            self.log("Совпадений не найдено");
            return;
        }
        if forward {
            self.find_match_index = (self.find_match_index + 1) % self.find_matches.len();
        } else {
            self.find_match_index = if self.find_match_index == 0 {
                self.find_matches.len() - 1
            } else {
                self.find_match_index - 1
            };
        }
        let byte_idx = self.find_matches[self.find_match_index];
        let result = self.active_tab().map(|tab| {
            let char_idx = byte_to_char_index(&tab.content, byte_idx);
            let (line, col) = cursor_line_col(&tab.content, char_idx);
            (char_idx, line, col)
        });
        if let Some((char_idx, line, col)) = result {
            self.find_jump = Some(char_idx);
            self.status = format!(
                "Совпадение {}/{} (строка {}, столбец {})",
                self.find_match_index + 1,
                self.find_matches.len(),
                line,
                col
            );
        }
    }
}

impl eframe::App for CoreIdeApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.persist_settings(true);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_run_task();
        self.poll_git_branch();

        // ????????? ????: ?????????? ??? ????? ? ????????? ????????????? ?????????
        let dirty_count = self.tabs.iter().filter(|tab| tab.dirty).count();
        let active_name = self
            .active_tab()
            .map(|t| t.title.clone())
            .unwrap_or_else(|| "CoreIDE".to_string());
        let dirty_mark = if dirty_count > 0 { "? " } else { "" };
        let branch_part = self
            .git_branch
            .as_ref()
            .map(|b| format!("  [{b}]"))
            .unwrap_or_default();
        let title = format!("{dirty_mark}{active_name}{branch_part} ? CoreIDE");
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
        self.poll_project_search();
        if matches!(self.run_task.status, RunStatus::Running) || self.project_search.running {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        self.refresh_theme();
        let t = self.theme().clone();
        let style_key = (
            self.settings.font_size.to_bits(),
            self.settings.dark_mode,
            self.settings.seed_color,
        );
        if self.style_key != Some(style_key) {
            apply_material_style(ctx, &t, self.settings.font_size);
            self.style_key = Some(style_key);
        }

        // Keyboard shortcuts
        let (
            ctrl_s,
            ctrl_o,
            ctrl_n,
            ctrl_w,
            ctrl_tab,
            ctrl_shift_tab,
            ctrl_p,
            ctrl_f,
            ctrl_shift_f,
            ctrl_shift_s,
            ctrl_comma,
            escape,
        ) = ctx.input(|i| {
            (
                i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::S),
                i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::O),
                i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::N),
                i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::W),
                i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::Tab),
                i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::Tab),
                i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::P),
                i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::F),
                i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::F),
                i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::S),
                i.modifiers.command && i.key_pressed(egui::Key::Comma),
                i.key_pressed(egui::Key::Escape),
            )
        });
        if ctrl_s {
            self.save_active();
        }
        if ctrl_shift_s {
            self.save_active_as();
        }
        if ctrl_o {
            self.open_file_dialog();
        }
        if ctrl_n {
            self.new_tab();
        }
        if ctrl_w {
            self.close_active_tab();
        }
        if ctrl_tab {
            self.next_tab();
        }
        if ctrl_shift_tab {
            self.prev_tab();
        }
        if ctrl_p {
            self.command_palette_open = !self.command_palette_open;
            self.command_palette_query.clear();
            self.command_palette_selected = 0;
        }
        if ctrl_shift_f {
            self.open_project_search();
        }
        if ctrl_f {
            self.find_open = true;
            self.find_focus_next = true;
            self.recompute_find_matches();
        }
        if ctrl_comma {
            self.sidebar_tab = SidebarTab::Settings;
            self.settings.show_sidebar = true;
        }
        if escape {
            if self.show_shortcuts {
                self.show_shortcuts = false;
            } else {
                self.command_palette_open = false;
                self.command_palette_query.clear();
                self.command_palette_selected = 0;
                self.find_open = false;
            }
        }

        // Top bar
        let top_panel = egui::TopBottomPanel::top("top_bar")
            .frame(
                glass_frame(&t, t.glass_fill(theme::GlassKind::Panel), 0, true)
                    .inner_margin(egui::Margin::symmetric(14, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("CoreIDE")
                            .size(22.0)
                            .strong()
                            .color(t.primary),
                    );
                    ui.label(
                        RichText::new("локальный редактор")
                            .small()
                            .color(t.on_surface_variant),
                    );
                    ui.add_space(12.0);

                    if material_button(ui, "Новый", &t, true).clicked() {
                        self.new_tab();
                    }
                    if material_button(ui, "Открыть", &t, false).clicked() {
                        self.open_file_dialog();
                    }
                    if material_button(ui, "????????", &t, false).clicked() {
                        self.command_palette_open = true;
                        self.command_palette_selected = 0;
                        self.command_palette_query.clear();
                    }
                    if material_button(ui, "Сохранить", &t, false).clicked() {
                        self.save_active();
                    }
                    if material_button(ui, "Сохранить как", &t, false).clicked() {
                        self.save_active_as();
                    }

                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);
                    let build_label = if matches!(self.run_task.status, RunStatus::Running) {
                        "Сборка..."
                    } else {
                        "Собрать"
                    };
                    if material_button(ui, build_label, &t, false).clicked() {
                        self.run_build();
                    }
                    if material_button(ui, "Запуск", &t, false).clicked() {
                        self.run_project();
                    }

                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.label(RichText::new("Команда").small().color(t.on_surface_variant));
                    let cmd_resp = ui.add(
                        egui::TextEdit::singleline(&mut self.command_input)
                            .desired_width(260.0)
                            .hint_text("help / build / run / open / save / ..."),
                    );
                    let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if cmd_resp.lost_focus() && enter_pressed {
                        let cmd = self.command_input.clone();
                        self.execute_command(&cmd);
                        self.command_input.clear();
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let mode_label = if self.settings.dark_mode {
                            "Тёмная"
                        } else {
                            "Светлая"
                        };
                        if material_button(ui, mode_label, &t, false).clicked() {
                            self.toggle_theme();
                        }
                        if material_button(ui, "Палитра", &t, false).clicked() {
                            self.command_palette_open = true;
                            self.command_palette_selected = 0;
                            self.command_palette_query.clear();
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
                ui.add_space(2.0);
                ui.label(
                    RichText::new(&self.command_hint)
                        .small()
                        .color(t.on_surface_variant),
                );
            });
        let top_rect = top_panel.response.rect;
        let top_painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Middle,
            egui::Id::new("top_glass_sheen"),
        ));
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
                    let dirty_count = self.tabs.iter().filter(|tab| tab.dirty).count();
                    let (line_count, cursor_line, cursor_col, lang) =
                        if let Some(tab) = self.active_tab() {
                            (
                                tab.line_count(),
                                tab.cursor_line,
                                tab.cursor_col,
                                tab.language.clone(),
                            )
                        } else {
                            (0, 1, 1, "Plain Text".to_string())
                        };
                    let status_color = if dirty { t.warn } else { t.on_surface_variant };
                    ui.label(RichText::new(&self.status).color(status_color).small());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new("CoreIDE 0.1.0")
                                .small()
                                .color(t.on_surface_variant),
                        );
                        ui.separator();
                        ui.label(
                            RichText::new(format!("????????: {}", self.settings.tab_size))
                                .small()
                                .color(t.on_surface_variant),
                        );
                        ui.separator();
                        ui.label(
                            RichText::new(format!("?????: {}", line_count))
                                .small()
                                .color(t.on_surface_variant),
                        );
                        ui.separator();
                        ui.label(
                            RichText::new(format!("??? {}, ???? {}", cursor_line, cursor_col))
                                .small()
                                .color(t.primary),
                        );
                        ui.separator();
                        ui.label(RichText::new("UTF-8").small().color(t.on_surface_variant));
                        ui.separator();
                        if dirty_count > 0 {
                            ui.label(
                                RichText::new(format!("? ???????????: {dirty_count}"))
                                    .small()
                                    .color(t.warn),
                            );
                        } else {
                            ui.label(RichText::new("? ??? ?????????").small().color(t.ok));
                        }
                        ui.separator();
                        if let Some(branch) = &self.git_branch {
                            ui.label(
                                RichText::new(format!("? {branch}"))
                                    .small()
                                    .color(t.secondary),
                            );
                            ui.separator();
                        }
                        ui.label(RichText::new(lang).small().color(t.secondary));
                    });
                });
            });
        let status_rect = status_panel.response.rect;
        let status_painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Middle,
            egui::Id::new("status_glass_sheen"),
        ));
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
                        ui.selectable_value(&mut self.bottom_tab, BottomTab::Terminal, "Терминал");
                        ui.selectable_value(&mut self.bottom_tab, BottomTab::Problems, "Проблемы");
                        ui.selectable_value(&mut self.bottom_tab, BottomTab::Output, "Вывод");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Скрыть панель").clicked() { self.settings.show_bottom_panel = false; self.mark_settings_dirty(); }
                        });
                    });
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(4.0);
                    match self.bottom_tab {
                        BottomTab::Terminal => {
                            ui.label(RichText::new("Встроенный терминал пока в разработке.").color(t.on_surface_variant));
                            ui.add_space(4.0);
                            ui.label(RichText::new("Для сборки и запуска используйте кнопки \"Собрать\" / \"Запуск\" или команды build / run.").small().color(t.on_surface_variant));
                            ui.add_space(4.0);
                            ui.monospace("cargo build");
                            ui.monospace("cargo run");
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
                                ui.label(RichText::new("Проблем не обнаружено.").color(t.ok));
                            } else {
                                if dirty_count > 0 {
                                    ui.label(RichText::new(format!("Несохранённых файлов: {dirty_count}")).color(t.warn));
                                    for tab in &self.tabs {
                                        if tab.dirty { ui.label(format!("- {} (есть несохранённые изменения)", tab.title)); }
                                    }
                                }
                                if large_files > 0 {
                                    ui.label(RichText::new("Активный файл большой: подсветка синтаксиса упрощена для скорости.").color(t.warn));
                                }
                                if let Some(m) = missing_path {
                                    ui.label(RichText::new(format!("Файл активной вкладки не найден на диске: {m}")).color(t.warn));
                                }
                            }
                        }
                        BottomTab::Output => {
                            ui.horizontal_wrapped(|ui| {
                                let running = matches!(self.run_task.status, RunStatus::Running);
                                if material_button(ui, "??????", &t, !running).clicked() { self.run_build(); }
                                if material_button(ui, "??????", &t, !running).clicked() { self.run_project(); }
                                if material_button(ui, "????", &t, running).clicked() { self.stop_run_task(); }
                                if material_button(ui, "????????", &t, false).clicked() { self.clear_run_output(); }
                                if material_button(ui, "?????????? ?????", &t, false).clicked() {
                                    let text_out = self.run_task.output.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join("
");
                                    if text_out.is_empty() {
                                        let log = self.action_log.to_vec().join("
");
                                        ui.ctx().copy_text(log);
                                        self.status = "?????????? ?????? ????????".to_string();
                                    } else {
                                        ui.ctx().copy_text(text_out);
                                        self.status = "????? ?????????? ? ????? ??????".to_string();
                                    }
                                }
                                ui.separator();
                                let (status_text, status_color) = match self.run_task.status {
                                    RunStatus::Idle => ("????????".to_string(), t.on_surface_variant),
                                    RunStatus::Running => ("???????????...".to_string(), t.running),
                                    RunStatus::Success => (
                                        format!("??????? (??? {})", self.run_task.exit_code.unwrap_or(0)),
                                        t.ok,
                                    ),
                                    RunStatus::Failed => {
                                        let code = self
                                            .run_task
                                            .exit_code
                                            .map(|c| c.to_string())
                                            .unwrap_or_else(|| "?".to_string());
                                        (format!("?????? (??? {})", code), t.error)
                                    }
                                    RunStatus::Stopped => ("???????????".to_string(), t.warn),
                                };
                                ui.label(RichText::new(status_text).small().color(status_color));
                                if let Some(started) = self.run_task.started_at {
                                    let elapsed = if let Some(done) = self.run_task.finished_at {
                                        done.duration_since(started)
                                    } else {
                                        started.elapsed()
                                    };
                                    ui.label(RichText::new(format!("{:.1} с", elapsed.as_secs_f32())).small().color(t.on_surface_variant));
                                }
                            });
                            ui.add_space(4.0);
                            if !self.run_task.command.is_empty() {
                                ui.label(RichText::new(format!("Команда: {}  •  Папка: {}", self.run_task.command, self.run_task.cwd.display())).small().color(t.on_surface_variant));
                                ui.add_space(2.0);
                            }
                            let mut goto: Option<(PathBuf, usize, usize)> = None;
                            egui::ScrollArea::vertical().max_height(160.0).stick_to_bottom(true).show(ui, |ui| {
                                if self.run_task.output.is_empty() {
                                    ui.label(RichText::new("Вывод сборки/запуска появится здесь. Нажмите «Собрать» или «Запуск».").small().color(t.on_surface_variant));
                                    ui.add_space(6.0);
                                    ui.label(RichText::new("Журнал действий:").small().color(t.on_surface_variant));
                                    for line in self.action_log.iter().rev().take(20).rev() {
                                        ui.monospace(line);
                                    }
                                } else {
                                    for line in &self.run_task.output {
                                        if let Some(link) = &line.link {
                                            let resp = ui.add(egui::Label::new(RichText::new(&line.text).monospace().color(t.primary)).sense(egui::Sense::click()));
                                            if resp.on_hover_text(format!("Открыть {}:{}:{}", link.path.display(), link.line, link.col)).clicked() {
                                                goto = Some((link.path.clone(), link.line, link.col));
                                            }
                                        } else {
                                            ui.monospace(&line.text);
                                        }
                                    }
                                }
                            });
                            if let Some((p, l, c)) = goto {
                                self.goto_file_line(p, l, c);
                            }
                        }
                    }
                });
            let bottom_rect = bottom_panel.response.rect;
            let bottom_painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Middle,
                egui::Id::new("bottom_glass_sheen"),
            ));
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
                        ui.selectable_value(
                            &mut self.sidebar_tab,
                            SidebarTab::Explorer,
                            "Проводник",
                        );
                        ui.selectable_value(&mut self.sidebar_tab, SidebarTab::Search, "Поиск");
                        ui.selectable_value(
                            &mut self.sidebar_tab,
                            SidebarTab::Settings,
                            "Настройки",
                        );
                        ui.selectable_value(&mut self.sidebar_tab, SidebarTab::Account, "Аккаунт");
                    });
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);
                    match self.sidebar_tab {
                        SidebarTab::Explorer => self.draw_explorer(ui, &t),
                        SidebarTab::Search => self.draw_project_search(ui, &t),
                        SidebarTab::Settings => self.draw_settings(ui, &t),
                        SidebarTab::Account => self.draw_account(ui, &t),
                    }
                });
            let side_rect = side_panel.response.rect;
            let side_painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Middle,
                egui::Id::new("sidebar_glass_sheen"),
            ));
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

                if self.tabs.get(active).is_none() {
                    // ?????????????? ????? (?????? ????????)
                    let welcome_frame = egui::Frame::new()
                        .fill(tclone.glass_card)
                        .stroke(Stroke::new(1.0_f32, tclone.interactive_stroke(theme::InteractiveState::Rest)))
                        .corner_radius(egui::CornerRadius::same(16))
                        .shadow(glass_shadow(&tclone, false))
                        .inner_margin(egui::Margin::symmetric(28, 24));
                    let resp = welcome_frame.show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(18.0);
                            ui.label(RichText::new("CoreIDE").size(34.0).strong().color(tclone.primary));
                            ui.add_space(6.0);
                            ui.label(RichText::new("?????? ???????? ???? ?? Rust + egui").size(16.0).color(tclone.on_surface_variant));
                            ui.add_space(18.0);
                            ui.label(RichText::new("??????? ??????").size(18.0).strong().color(tclone.on_surface));
                            ui.add_space(10.0);
                        });
                        ui.add_space(4.0);
                        let hints = [
                            ("Ctrl+O", "??????? ????"),
                            ("Ctrl+N", "????? ????"),
                            ("Ctrl+P", "??????? ??????"),
                            ("Ctrl+Shift+F", "????? ?? ???????"),
                            ("Ctrl+S", "????????? ????"),
                            ("Ctrl+F", "????? ? ?????"),
                            ("??????? / ?????????", "?????? ?? ??????? ?????? ??? ??????? build/run"),
                            ("Ctrl+,", "?????????"),
                        ];
                        for (key, desc) in hints {
                            ui.horizontal(|ui| {
                                let key_frame = egui::Frame::new()
                                    .fill(tclone.glass_fill(theme::GlassKind::Panel))
                                    .stroke(Stroke::new(1.0_f32, tclone.interactive_stroke(theme::InteractiveState::Rest)))
                                    .corner_radius(egui::CornerRadius::same(6))
                                    .inner_margin(egui::Margin::symmetric(8, 4));
                                key_frame.show(ui, |ui| {
                                    ui.label(RichText::new(key).monospace().strong().color(tclone.primary));
                                });
                                ui.add_space(8.0);
                                ui.label(RichText::new(desc).color(tclone.on_surface));
                            });
                            ui.add_space(6.0);
                        }
                        ui.add_space(12.0);
                        ui.horizontal_wrapped(|ui| {
                            if material_button(ui, "??????? ????", &tclone, true).clicked() {
                                self.open_file_dialog();
                            }
                            if material_button(ui, "??????? ?????", &tclone, false).clicked() {
                                self.open_folder_dialog();
                            }
                            if material_button(ui, "????? ????", &tclone, false).clicked() {
                                self.new_tab();
                            }
                        });
                        ui.add_space(8.0);
                        ui.label(RichText::new("?????????: ????? ?????????? ????? ? ?????? ????? ??? ??????? ???????? ????? ????? Ctrl+P.").small().color(tclone.on_surface_variant));
                    });
                    paint_glass_sheen(ui.painter(), resp.response.rect, &tclone, 16);
                    return;
                }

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
                                let path_text = tab.path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "(не сохранён на диск)".to_string());
                                ui.label(RichText::new(path_text.as_str()).small().color(tclone.on_surface_variant));
                                if tab.path.is_some()
                                    && ui
                                        .small_button("Копировать путь")
                                        .on_hover_text("Скопировать путь к файлу")
                                        .clicked()
                                {
                                    ui.ctx().copy_text(path_text.clone());
                                }
                                ui.separator();
                                ui.label(RichText::new("Язык").small().color(tclone.on_surface_variant));
                                egui::ComboBox::from_id_salt("language_selector")
                                    .selected_text(tab.language.as_str())
                                    .show_ui(ui, |ui| {
                                        for lang in language_options() {
                                            ui.selectable_value(&mut tab.language, (*lang).to_string(), *lang);
                                        }
                                    });
                                if ui.small_button("Авто").on_hover_text("Определить язык по файлу/содержимому").clicked() {
                                    let detected = tab.path.as_ref().map(|p| detect_language(p, &tab.content)).unwrap_or_else(|| detect_language_from_content(&tab.content));
                                    tab.language = detected;
                                }
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(RichText::new(format!("Таб: {tab_size} проб.")).small().color(tclone.on_surface_variant));
                                    ui.separator();
                                    ui.label(RichText::new(format!("Байт: {}", tab.content.len())).small().color(tclone.on_surface_variant));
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
                                ui.label(RichText::new("Поиск").small().color(tclone.on_surface_variant));
                                let resp = ui.add(egui::TextEdit::singleline(&mut self.find_query).desired_width(240.0).hint_text("Найти в файле (Enter — дальше)"));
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
                                if ui.small_button("Назад").clicked() { find_prev_clicked = true; }
                                if ui.small_button("Далее").clicked() { find_next_clicked = true; }
                                if ui.small_button("Закрыть").clicked() { find_close_clicked = true; }
                                let count = self.find_matches.len();
                                let label = if self.find_query.is_empty() {
                                    "Введите текст для поиска".to_string()
                                } else if count == 0 {
                                    "Совпадений не найдено".to_string()
                                } else {
                                    format!("{} из {} совпадений", (self.find_match_index + 1).min(count), count)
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
                            ui.label(RichText::new("Большой файл: подсветка синтаксиса упрощена для скорости.").small().color(tclone.warn));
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
        self.draw_shortcuts_window(ctx, &t);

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
                let label = if dirty {
                    format!("● {title}")
                } else {
                    title.clone()
                };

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
                    .stroke(Stroke::new(
                        if active { 1.2_f32 } else { 1.0_f32 },
                        stroke_color,
                    ))
                    .corner_radius(egui::CornerRadius::same(14))
                    .shadow(glass_shadow(t, active))
                    .inner_margin(egui::Margin::symmetric(10, 6));

                let frame_resp = frame.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let text_color = if active {
                            t.on_surface
                        } else {
                            t.on_surface_variant
                        };
                        let btn = egui::Button::new(RichText::new(label).color(text_color))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE)
                            .corner_radius(egui::CornerRadius::same(10));
                        let resp = ui.add(btn).on_hover_text(format!("{title}  |  {lang}"));
                        if resp.clicked() {
                            to_activate = Some(i);
                        }
                        let close = egui::Button::new(
                            RichText::new("×").size(13.0).color(t.on_surface_variant),
                        )
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::NONE)
                        .corner_radius(egui::CornerRadius::same(8));
                        if ui.add(close).on_hover_text("Закрыть вкладку").clicked() {
                            to_close = Some(i);
                        }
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
                        [
                            egui::pos2(rect.min.x + 10.0, y),
                            egui::pos2(rect.max.x - 10.0, y),
                        ],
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
                    if self.find_open {
                        self.recompute_find_matches();
                    }
                }
            }
            if let Some(i) = to_close {
                self.close_tab(i);
            }

            // quick new tab button
            let plus = egui::Button::new(RichText::new("+").color(t.primary))
                .fill(t.glass_fill(theme::GlassKind::Panel))
                .stroke(Stroke::new(
                    1.0_f32,
                    t.interactive_stroke(theme::InteractiveState::Rest),
                ))
                .corner_radius(egui::CornerRadius::same(12));
            let plus_resp = ui.add(plus).on_hover_text("Новая вкладка (Ctrl+N)");
            if plus_resp.clicked() {
                self.new_tab();
            }
            if plus_resp.hovered() {
                ui.painter().rect_stroke(
                    plus_resp.rect.expand(1.0),
                    egui::CornerRadius::same(13),
                    Stroke::new(
                        1.0_f32,
                        t.interactive_stroke(theme::InteractiveState::Hover),
                    ),
                    egui::StrokeKind::Outside,
                );
            }
        });

        // Явное подтверждение закрытия грязной вкладки (без потери данных).
        if let Some(idx) = self.pending_close_tab {
            if let Some(tab) = self.tabs.get(idx) {
                let title = tab.title.clone();
                ui.add_space(6.0);
                let frame = egui::Frame::new()
                    .fill(theme::mix(t.warn_container, t.glass_panel, 0.35))
                    .stroke(Stroke::new(1.0_f32, theme::with_alpha(t.warn, 180)))
                    .corner_radius(egui::CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(10, 8));
                frame.show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "Вкладка «{title}» содержит несохранённые изменения."
                            ))
                            .color(t.on_surface)
                            .strong(),
                        );
                        if material_button(ui, "Сохранить и закрыть", t, true).clicked()
                        {
                            self.save_and_close_pending();
                        }
                        if material_button(ui, "Закрыть без сохранения", t, false).clicked()
                        {
                            self.discard_pending_close();
                        }
                        if ui.small_button("Отмена").clicked() {
                            self.pending_close_tab = None;
                            self.status = "Закрытие отменено.".to_string();
                        }
                    });
                });
            } else {
                self.pending_close_tab = None;
            }
        }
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

        match std::fs::read_dir(&self.explorer_dir) {
            Ok(read_dir) => {
                let mut entries: Vec<FileEntry> = read_dir
                    .flatten()
                    .filter_map(|entry| {
                        let path = entry.path();
                        let name = entry.file_name().to_string_lossy().to_string();
                        if name.starts_with(".git")
                            || name == "target"
                            || name == ".opencode"
                            || name == "node_modules"
                        {
                            return None;
                        }
                        let is_dir = path.is_dir();
                        Some(FileEntry { name, path, is_dir })
                    })
                    .collect();
                entries.sort_by(|a, b| {
                    (!a.is_dir)
                        .cmp(&(!b.is_dir))
                        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                });
                entries.truncate(250);
                self.explorer_entries = entries;
                self.explorer_last_refresh = Some(Instant::now());
                if force {
                    self.status = format!("Проводник обновлён: {}", self.explorer_dir.display());
                }
            }
            Err(e) => {
                self.explorer_entries.clear();
                self.explorer_last_refresh = Some(Instant::now());
                self.log(format!(
                    "Ошибка чтения папки {}: {e}",
                    self.explorer_dir.display()
                ));
            }
        }
    }

    fn open_project_search(&mut self) {
        self.settings.show_sidebar = true;
        self.sidebar_tab = SidebarTab::Search;
        self.status = "Поиск по проекту: введите запрос и нажмите «Найти»".to_string();
    }

    fn start_project_search(&mut self) {
        let query = self.project_search.query.trim().to_string();
        if query.is_empty() {
            self.project_search.status = ProjectSearchStatus::Idle;
            self.project_search.results.clear();
            self.project_search.last_error = Some("Введите текст для поиска.".to_string());
            self.project_search.running = false;
            return;
        }
        if self.project_search.running {
            self.status = "Поиск уже выполняется...".to_string();
            return;
        }

        let root = if self.explorer_dir.exists() {
            self.explorer_dir.clone()
        } else {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        };

        let (tx, rx) = mpsc::channel::<ProjectSearchMessage>();
        self.project_search.receiver = Some(rx);
        self.project_search.running = true;
        self.project_search.status = ProjectSearchStatus::Searching;
        self.project_search.results.clear();
        self.project_search.searched_files = 0;
        self.project_search.matched_count = 0;
        self.project_search.last_error = None;
        self.project_search.last_query = query.clone();
        self.status = format!("Поиск по проекту: \"{}\"...", query);
        self.log(format!(
            "Поиск по проекту: \"{}\" (папка: {})",
            query,
            root.display()
        ));

        thread::spawn(move || {
            project_search_worker(root, query, tx);
        });
    }

    fn poll_project_search(&mut self) {
        if !self.project_search.running {
            // Still drain any late messages if receiver exists.
        }
        let Some(rx) = self.project_search.receiver.as_ref() else {
            return;
        };

        let mut messages: Vec<ProjectSearchMessage> = Vec::new();
        while let Ok(msg) = rx.try_recv() {
            messages.push(msg);
            if messages.len() > 500 {
                break;
            }
        }
        if messages.is_empty() {
            return;
        }

        let mut finished = false;
        let mut truncated = false;
        for msg in messages {
            match msg {
                ProjectSearchMessage::Result(r) => {
                    self.project_search.matched_count =
                        self.project_search.matched_count.saturating_add(1);
                    self.project_search.results.push(r);
                }
                ProjectSearchMessage::Progress {
                    searched_files,
                    matched_count,
                } => {
                    self.project_search.searched_files = searched_files;
                    self.project_search.matched_count = matched_count;
                }
                ProjectSearchMessage::Done {
                    searched_files,
                    matched_count,
                    truncated: t,
                } => {
                    self.project_search.searched_files = searched_files;
                    self.project_search.matched_count = matched_count;
                    truncated = t;
                    finished = true;
                }
                ProjectSearchMessage::Error(e) => {
                    self.project_search.last_error = Some(e);
                    finished = true;
                }
            }
        }

        if finished {
            self.project_search.running = false;
            self.project_search.receiver = None;
            if let Some(err) = &self.project_search.last_error {
                self.project_search.status = ProjectSearchStatus::Done;
                self.status = format!("Ошибка поиска: {}", err);
                self.log(format!("Ошибка поиска по проекту: {}", err));
            } else if truncated {
                self.project_search.status = ProjectSearchStatus::Truncated;
                self.status = format!(
                    "Поиск завершён: {} совпадений (показаны первые), файлов проверено: {}",
                    self.project_search.matched_count, self.project_search.searched_files
                );
            } else {
                self.project_search.status = ProjectSearchStatus::Done;
                if self.project_search.results.is_empty() {
                    self.status = format!(
                        "Ничего не найдено (файлов проверено: {})",
                        self.project_search.searched_files
                    );
                } else {
                    self.status = format!(
                        "Поиск завершён: {} совпадений, файлов проверено: {}",
                        self.project_search.matched_count, self.project_search.searched_files
                    );
                }
            }
        }
    }

    fn draw_project_search(&mut self, ui: &mut egui::Ui, t: &theme::MaterialTheme) {
        ui.label(
            RichText::new("Поиск по проекту")
                .strong()
                .color(t.on_surface),
        );
        ui.label(
            RichText::new("Ищет по текстовым файлам в открытой папке проекта.")
                .small()
                .color(t.on_surface_variant),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!("Папка: {}", self.explorer_dir.display()))
                .small()
                .color(t.on_surface_variant),
        );
        ui.add_space(8.0);

        let mut trigger_search = false;
        ui.horizontal(|ui| {
            let resp = ui.add(
                egui::TextEdit::singleline(&mut self.project_search.query)
                    .desired_width(f32::INFINITY)
                    .hint_text("Например: TODO, fn main, ошибка..."),
            );
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                trigger_search = true;
            }
        });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            let can_search = !self.project_search.running;
            if ui
                .add_enabled(can_search, egui::Button::new("Найти"))
                .clicked()
            {
                trigger_search = true;
            }
            if ui
                .add_enabled(
                    self.project_search.running,
                    egui::Button::new("Идёт поиск..."),
                )
                .clicked()
            {
                // no-op; button indicates state
            }
            if ui.button("Очистить").clicked() {
                self.project_search.query.clear();
                self.project_search.results.clear();
                self.project_search.status = ProjectSearchStatus::Idle;
                self.project_search.last_error = None;
                self.project_search.matched_count = 0;
                self.project_search.searched_files = 0;
                self.status = "Поиск по проекту очищен".to_string();
            }
        });

        if trigger_search {
            self.start_project_search();
        }

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(6.0);

        match self.project_search.status {
            ProjectSearchStatus::Idle => {
                if let Some(err) = &self.project_search.last_error {
                    ui.label(RichText::new(err).small().color(t.warn));
                } else {
                    ui.label(
                        RichText::new("Введите запрос и нажмите «Найти» (или Enter).")
                            .small()
                            .color(t.on_surface_variant),
                    );
                }
            }
            ProjectSearchStatus::Searching => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new("Идёт поиск...").small().color(t.warn));
                });
                ui.label(
                    RichText::new(format!(
                        "Проверено файлов: {} • Найдено совпадений: {}",
                        self.project_search.searched_files, self.project_search.matched_count
                    ))
                    .small()
                    .color(t.on_surface_variant),
                );
            }
            ProjectSearchStatus::Done => {
                if let Some(err) = &self.project_search.last_error {
                    ui.label(
                        RichText::new(format!("Ошибка: {}", err))
                            .small()
                            .color(t.warn),
                    );
                } else if self.project_search.results.is_empty() {
                    ui.label(
                        RichText::new("Ничего не найдено.")
                            .small()
                            .color(t.on_surface_variant),
                    );
                } else {
                    ui.label(
                        RichText::new(format!(
                            "Найдено: {} (файлов проверено: {})",
                            self.project_search.matched_count, self.project_search.searched_files
                        ))
                        .small()
                        .color(t.ok),
                    );
                }
            }
            ProjectSearchStatus::Truncated => {
                ui.label(
                    RichText::new(format!(
                        "Показаны первые {} результатов (лимит достигнут). Уточните запрос.",
                        self.project_search.results.len()
                    ))
                    .small()
                    .color(t.warn),
                );
                ui.label(
                    RichText::new(format!(
                        "Файлов проверено: {}",
                        self.project_search.searched_files
                    ))
                    .small()
                    .color(t.on_surface_variant),
                );
            }
        }

        ui.add_space(6.0);

        let mut goto: Option<(PathBuf, usize)> = None;
        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .max_height(420.0)
            .show(ui, |ui| {
                if self.project_search.results.is_empty()
                    && !self.project_search.running
                    && self.project_search.status != ProjectSearchStatus::Idle
                {
                    // message already shown above
                }
                for r in &self.project_search.results {
                    let file_name = r
                        .path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("(файл)");
                    let rel = r
                        .path
                        .strip_prefix(&self.explorer_dir)
                        .ok()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| r.path.display().to_string());
                    let label = format!("{}:{}  {}", rel, r.line, r.snippet);
                    let resp = ui.add(
                        egui::Button::new(RichText::new(label).small().color(t.on_surface))
                            .wrap()
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::new(1.0_f32, Color32::TRANSPARENT)),
                    );
                    if resp.clicked() {
                        goto = Some((r.path.clone(), r.line));
                    }
                    resp.on_hover_text(format!("Открыть {} (строка {})", file_name, r.line));
                }
            });

        if let Some((path, line)) = goto {
            self.goto_file_line(path, line, 1);
        }
    }

    fn draw_explorer(&mut self, ui: &mut egui::Ui, t: &theme::MaterialTheme) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Проводник").strong().color(t.on_surface));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Обновить").clicked() {
                    self.refresh_explorer(true);
                }
            });
        });
        ui.label(
            RichText::new(self.explorer_dir.display().to_string())
                .small()
                .color(t.on_surface_variant),
        );
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if ui.small_button("Вверх").clicked() {
                if let Some(parent) = self.explorer_dir.parent() {
                    self.explorer_dir = parent.to_path_buf();
                    self.refresh_explorer(true);
                }
            }
            if ui.small_button("Открыть папку...").clicked() {
                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                    self.explorer_dir = folder;
                    self.refresh_explorer(true);
                    self.log(format!("Папка: {}", self.explorer_dir.display()));
                }
            }
            if ui.small_button("Открыть файл...").clicked() {
                self.open_file_dialog();
            }
            let locate_path = self.active_tab().and_then(|tab| tab.path.clone());
            if ui.small_button("К активному файлу").clicked() {
                if let Some(p) = locate_path {
                    if let Some(parent) = p.parent() {
                        self.explorer_dir = parent.to_path_buf();
                        self.refresh_explorer(true);
                    }
                } else {
                    self.log("Активная вкладка не связана с файлом на диске");
                }
            }
        });
        ui.add_space(6.0);

        self.refresh_explorer(false);

        let mut open_path: Option<PathBuf> = None;
        let mut nav_dir: Option<PathBuf> = None;
        egui::ScrollArea::vertical()
            .max_height(300.0)
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                if self.explorer_entries.is_empty() {
                    let msg = if !self.explorer_dir.exists() {
                        "Папка не найдена. Проверьте путь или выберите другую папку."
                    } else if self.explorer_dir.is_file() {
                        "Выбранный путь указывает на файл, а не на папку."
                    } else {
                        "Папка пуста или недоступна для чтения."
                    };
                    ui.label(RichText::new(msg).small().color(t.on_surface_variant));
                    ui.label(
                        RichText::new("Нажмите «Обновить», чтобы попробовать ещё раз.")
                            .small()
                            .color(t.on_surface_variant),
                    );
                }
                for entry in &self.explorer_entries {
                    let prefix = if entry.is_dir { "[D]" } else { "[F]" };
                    let label = format!("{prefix} {}", entry.name);
                    let is_active = self
                        .active_tab()
                        .and_then(|tab| tab.path.as_ref())
                        .map(|p| p == &entry.path)
                        .unwrap_or(false);
                    let resp = ui.selectable_label(is_active, label);
                    if resp.clicked() {
                        if entry.is_dir {
                            nav_dir = Some(entry.path.clone());
                        } else {
                            open_path = Some(entry.path.clone());
                        }
                    }
                    resp.on_hover_text(entry.path.display().to_string());
                }
            });

        if let Some(path) = open_path {
            self.open_path(path);
        }
        if let Some(dir) = nav_dir {
            self.explorer_dir = dir;
            self.refresh_explorer(true);
        }

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Недавние файлы").strong().color(t.on_surface));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Очистить").clicked() {
                    self.settings.recent_files.clear();
                    self.mark_settings_dirty();
                }
            });
        });
        if self.settings.recent_files.is_empty() {
            ui.label(
                RichText::new("Пока нет недавних файлов")
                    .small()
                    .color(t.on_surface_variant),
            );
        } else {
            let recent: Vec<String> = self
                .settings
                .recent_files
                .iter()
                .take(10)
                .cloned()
                .collect();
            let mut open_recent: Option<PathBuf> = None;
            let mut missing: Option<String> = None;
            for p in &recent {
                let pb = PathBuf::from(p);
                let name = pb
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or(p.as_str())
                    .to_string();
                let row = ui.small_button(&name).on_hover_text(p.as_str());
                if row.clicked() {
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
                self.settings.recent_files.retain(|x| x != &m);
                self.mark_settings_dirty();
                self.log(format!("Файл не найден (удалён из недавних): {m}"));
            }
        }
    }

    fn draw_settings(&mut self, ui: &mut egui::Ui, t: &theme::MaterialTheme) {
        ui.label(
            RichText::new("Настройки")
                .strong()
                .size(18.0)
                .color(t.on_surface),
        );
        ui.label(
            RichText::new("Изменения сохраняются локально (автосохранение с небольшой задержкой).")
                .small()
                .color(t.on_surface_variant),
        );
        ui.add_space(10.0);

        egui::Frame::new()
            .fill(t.glass_card)
            .stroke(Stroke::new(
                1.0_f32,
                t.interactive_stroke(theme::InteractiveState::Rest),
            ))
            .corner_radius(egui::CornerRadius::same(14))
            .shadow(glass_shadow(t, false))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.label(RichText::new("Внешний вид").strong().color(t.on_surface));
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Акцентный цвет")
                        .small()
                        .color(t.on_surface_variant),
                );
                let mut rgb = self.settings.seed_color;
                if ui.color_edit_button_srgb(&mut rgb).changed() {
                    self.settings.seed_color = rgb;
                    self.mark_settings_dirty();
                    self.refresh_theme();
                }
                ui.add_space(8.0);
                let mut changed = false;
                changed |= ui
                    .checkbox(&mut self.settings.dark_mode, "Тёмная тема")
                    .changed();
                changed |= ui
                    .checkbox(&mut self.settings.show_sidebar, "Показывать боковую панель")
                    .changed();
                changed |= ui
                    .checkbox(
                        &mut self.settings.show_bottom_panel,
                        "Показывать нижнюю панель",
                    )
                    .changed();
                if changed {
                    self.mark_settings_dirty();
                    self.refresh_theme();
                }
            });

        ui.add_space(10.0);
        egui::Frame::new()
            .fill(t.glass_card)
            .stroke(Stroke::new(
                1.0_f32,
                t.interactive_stroke(theme::InteractiveState::Rest),
            ))
            .corner_radius(egui::CornerRadius::same(14))
            .shadow(glass_shadow(t, false))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.label(RichText::new("Редактор").strong().color(t.on_surface));
                ui.add_space(6.0);
                if ui
                    .add(
                        egui::Slider::new(&mut self.settings.font_size, 10.0..=28.0)
                            .step_by(1.0)
                            .text("Размер шрифта"),
                    )
                    .changed()
                {
                    self.mark_settings_dirty();
                }
                if ui
                    .add(
                        egui::Slider::new(&mut self.settings.tab_size, 2..=8)
                            .text("Размер табуляции (пробелы)"),
                    )
                    .changed()
                {
                    self.mark_settings_dirty();
                }
                ui.add_space(6.0);
                let mut changed = false;
                changed |= ui
                    .checkbox(&mut self.settings.line_numbers, "Номера строк")
                    .changed();
                changed |= ui
                    .checkbox(&mut self.settings.word_wrap, "Перенос строк")
                    .changed();
                changed |= ui
                    .checkbox(
                        &mut self.settings.auto_detect_language,
                        "Автоопределение языка",
                    )
                    .changed();
                if changed {
                    self.mark_settings_dirty();
                }
            });

        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            if material_button(ui, "Сохранить настройки", t, true).clicked() {
                self.persist_settings(true);
                self.log("Настройки сохранены");
            }
            if material_button(ui, "Сбросить настройки", t, false).clicked() {
                let account = self.settings.account.clone();
                let recent = self.settings.recent_files.clone();
                self.settings = Settings::default();
                self.settings.account = account;
                self.settings.recent_files = recent;
                self.refresh_theme();
                self.mark_settings_dirty();
                self.log("Настройки сброшены (аккаунт и недавние файлы сохранены)");
            }
            if material_button(ui, "??????? ???????", t, false).clicked() {
                self.show_shortcuts = true;
            }
        });

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(8.0);
        ui.label(
            RichText::new("Файл настроек")
                .small()
                .color(t.on_surface_variant),
        );
        ui.label(
            RichText::new(settings_path().display().to_string())
                .small()
                .monospace()
                .color(t.primary),
        );
        ui.add_space(6.0);
        ui.label(RichText::new("Горячие клавиши: Ctrl+S сохранить, Ctrl+O открыть, Ctrl+N новая вкладка, Ctrl+W закрыть, Ctrl+P палитра, Ctrl+F поиск, Ctrl+Tab следующая вкладка").small().color(t.on_surface_variant));
    }

    fn draw_account(&mut self, ui: &mut egui::Ui, t: &theme::MaterialTheme) {
        ui.label(
            RichText::new("Аккаунт")
                .strong()
                .size(18.0)
                .color(t.on_surface),
        );
        ui.label(
            RichText::new("Локальный режим (без сервера)")
                .small()
                .color(t.on_surface_variant),
        );
        ui.add_space(10.0);

        egui::Frame::new()
            .fill(t.glass_card)
            .stroke(Stroke::new(
                1.0_f32,
                t.interactive_stroke(theme::InteractiveState::Rest),
            ))
            .corner_radius(egui::CornerRadius::same(14))
            .shadow(glass_shadow(t, false))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                let status_text = if self.settings.account.signed_in {
                    "Вход выполнен"
                } else {
                    "Гость (вход не выполнен)"
                };
                ui.label(
                    RichText::new(status_text).color(if self.settings.account.signed_in {
                        t.ok
                    } else {
                        t.warn
                    }),
                );
                ui.add_space(8.0);

                ui.label("Эл. почта");
                let email_resp = ui.add(
                    egui::TextEdit::singleline(&mut self.settings.account.email)
                        .hint_text("you@example.com")
                        .desired_width(f32::INFINITY),
                );
                if email_resp.changed() {
                    self.mark_settings_dirty();
                }

                ui.add_space(6.0);
                ui.label("Имя");
                let name_resp = ui.add(
                    egui::TextEdit::singleline(&mut self.settings.account.display_name)
                        .hint_text("Разработчик")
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
                                self.settings.account.status =
                                    "Введите корректный email для входа.".into();
                                self.log("Аккаунт: некорректный email");
                            } else {
                                self.settings.account.signed_in = true;
                                if self.settings.account.display_name.trim().is_empty() {
                                    let name = email
                                        .split('@')
                                        .next()
                                        .unwrap_or("Пользователь")
                                        .to_string();
                                    self.settings.account.display_name = name;
                                }
                                self.settings.account.status =
                                    "Вход выполнен (локальный режим).".into();
                                self.mark_settings_dirty();
                                self.log("Аккаунт: вход выполнен (локальный режим)");
                            }
                        }
                    } else {
                        if material_button(ui, "Выйти", t, false).clicked() {
                            self.settings.account.signed_in = false;
                            self.settings.account.status =
                                "Выход выполнен (локальный режим).".into();
                            self.mark_settings_dirty();
                            self.log("Аккаунт: выход выполнен");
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
                        "Пока нет действий".to_string()
                    } else {
                        self.settings.account.status.clone()
                    })
                    .color(t.on_surface),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Последняя синхронизация")
                        .small()
                        .color(t.on_surface_variant),
                );
                ui.label(
                    RichText::new(if self.settings.account.last_sync.is_empty() {
                        "Никогда".to_string()
                    } else {
                        self.settings.account.last_sync.clone()
                    })
                    .color(t.on_surface),
                );
            });

        ui.add_space(10.0);
        ui.label(
            RichText::new(
                "Примечание: это локальная заглушка. Реальный сервер можно подключить позже.",
            )
            .small()
            .color(t.on_surface_variant),
        );
    }

    fn draw_shortcuts_window(&mut self, ctx: &egui::Context, t: &theme::MaterialTheme) {
        if !self.show_shortcuts {
            return;
        }
        let mut open = self.show_shortcuts;
        let gs = t.glass_style(theme::GlassKind::Popover);
        let window_frame = egui::Frame::new()
            .fill(gs.fill)
            .stroke(Stroke::new(1.0_f32, gs.stroke))
            .corner_radius(egui::CornerRadius::same(gs.radius))
            .shadow(shadow_from_spec(t.shadow_spec(theme::ShadowKind::Popover)))
            .inner_margin(egui::Margin::same(14));

        let resp = egui::Window::new("??????? ???????")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .frame(window_frame)
            .show(ctx, |ui| {
                ui.set_min_width(420.0);
                ui.label(
                    RichText::new("Основные сочетания клавиш")
                        .strong()
                        .color(t.on_surface),
                );
                ui.add_space(8.0);

                let shortcuts: [(&str, &str); 14] = [
                    ("Ctrl+O", "??????? ????"),
                    ("Ctrl+N", "????? ???????"),
                    ("Ctrl+S", "????????? ????"),
                    ("Ctrl+Shift+S", "????????? ???..."),
                    ("Ctrl+F", "????? ?? ?????"),
                    ("Ctrl+Shift+F", "????? ?? ???????"),
                    ("Ctrl+P", "??????? ??????"),
                    ("Ctrl+W", "??????? ???????"),
                    ("Ctrl+Tab", "????????? ???????"),
                    ("Ctrl+,", "??????? ?????????"),
                    ("??????? ???????", "?????? ??????? (???? ???? ???????)"),
                    ("??????? ???????", "?????? ??????? (???? ???? ???????)"),
                    ("Esc", "??????? ??????? / ????"),
                    ("Enter", "??????????? ???????? ? ???????"),
                ];

                egui::Grid::new("shortcuts_grid")
                    .num_columns(2)
                    .spacing([24.0, 8.0])
                    .striped(true)
                    .show(ui, |ui| {
                        for (keys, desc) in shortcuts {
                            ui.label(RichText::new(keys).monospace().strong().color(t.primary));
                            ui.label(RichText::new(desc).color(t.on_surface));
                            ui.end_row();
                        }
                    });

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Закрыть: Esc или кнопка")
                            .small()
                            .color(t.on_surface_variant),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if material_button(ui, "???????", t, true).clicked() {
                            self.show_shortcuts = false;
                        }
                    });
                });
            });

        if let Some(inner) = &resp {
            let rect = inner.response.rect;
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("shortcuts_glass_sheen"),
            ));
            paint_glass_sheen(&painter, rect, t, gs.radius);
        }

        if !open {
            self.show_shortcuts = false;
        }
    }

    fn draw_command_palette(&mut self, ctx: &egui::Context, t: &theme::MaterialTheme) {
        if !self.command_palette_open {
            return;
        }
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

        let palette_resp = egui::Window::new("Палитра команд")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 80.0])
            .frame(window_frame)
            .show(ctx, |ui| {
                ui.set_min_width(560.0);
                ui.label(RichText::new("Быстрые действия и команды").small().color(t.on_surface_variant));
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.command_palette_query)
                        .desired_width(f32::INFINITY)
                        .hint_text("Введите действие: открыть, сохранить, найти, тема, настройки..."),
                );
                if resp.changed() { self.command_palette_selected = 0; }
                resp.request_focus();

                let q = self.command_palette_query.trim().to_lowercase();
                let items: Vec<&CommandAction> = command_actions().iter().filter(|a| {
                    if q.is_empty() { return true; }
                    let hay = format!("{} {} {}", a.label.to_lowercase(), a.id, a.detail.to_lowercase());
                    hay.contains(&q)
                }).collect();
                // Keep stable order; small list so no extra scoring needed.
                let max_show = 10usize;
                let shown = items.len().min(max_show);
                if shown == 0 {
                    self.command_palette_selected = 0;
                } else if self.command_palette_selected >= shown {
                    self.command_palette_selected = shown.saturating_sub(1);
                }

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Найдено: {}", items.len())).small().color(t.on_surface_variant));
                    ui.label(RichText::new("Enter — выполнить, Esc — закрыть").small().color(t.on_surface_variant));
                });
                ui.separator();
                ui.add_space(6.0);

                for (visible_idx, action) in items.iter().take(max_show).enumerate() {
                    let selected = visible_idx == self.command_palette_selected;
                    let label = format!("{}  —  {}", action.label, action.detail);
                    let btn = egui::Button::new(RichText::new(label).color(if selected { t.on_primary_container } else { t.on_surface }))
                        .fill(if selected { t.primary_container } else { Color32::TRANSPARENT })
                        .stroke(Stroke::new(1.0_f32, if selected { t.primary } else { Color32::TRANSPARENT }))
                        .corner_radius(egui::CornerRadius::same(8));
                    if ui.add(btn).clicked() { run_action_id = Some(action.id); }
                }
                if shown == 0 {
                    let msg = if q.is_empty() {
                        "Нет доступных действий.".to_string()
                    } else {
                        "Ничего не найдено. Enter — выполнить как команду, например: help, open folder, theme dark.".to_string()
                    };
                    ui.label(RichText::new(msg).small().color(t.on_surface_variant));
                }

                // Recent files section
                let show_recent = q.is_empty() || "recent".contains(&q) || "open".contains(&q) || q.contains("недав") || q.contains("откры");
                if show_recent {
                    let recent: Vec<String> = self.settings.recent_files.iter().take(5).cloned().collect();
                    if !recent.is_empty() {
                        ui.add_space(8.0);
                        ui.label(RichText::new("Недавние файлы").small().color(t.on_surface_variant));
                        for p in recent {
                            let name = PathBuf::from(&p).file_name().and_then(|s| s.to_str()).unwrap_or(p.as_str()).to_string();
                            if ui.small_button(format!("Открыть: {name}")).on_hover_text(p.as_str()).clicked() {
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
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("palette_glass_sheen"),
            ));
            paint_glass_sheen(&painter, rect, t, gs.radius);
            // top accent
            let y = rect.min.y + 2.0;
            let accent = t.accent_gradient();
            painter.line_segment(
                [
                    egui::pos2(rect.min.x + 18.0, y),
                    egui::pos2(rect.max.x - 18.0, y),
                ],
                Stroke::new(
                    1.0_f32,
                    theme::with_alpha(accent.sheen, if t.dark { 90 } else { 140 }),
                ),
            );
        }
        if !open {
            self.command_palette_open = false;
        }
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
                self.log(format!("Недавний файл не найден (удалён из списка): {p}"));
            }
        }
    }
}

fn shadow_from_spec(spec: theme::ShadowSpec) -> egui::epaint::Shadow {
    egui::epaint::Shadow {
        offset: [0, spec.offset_y],
        blur: spec.blur,
        spread: spec.spread,
        color: spec.color,
    }
}

fn glass_shadow(t: &theme::MaterialTheme, strong: bool) -> egui::epaint::Shadow {
    let kind = if strong {
        theme::ShadowKind::Popover
    } else {
        theme::ShadowKind::Panel
    };
    shadow_from_spec(t.shadow_spec(kind))
}

fn glass_frame(
    t: &theme::MaterialTheme,
    fill: Color32,
    radius: u8,
    strong_shadow: bool,
) -> egui::Frame {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(
            1.0_f32,
            t.interactive_stroke(theme::InteractiveState::Rest),
        ))
        .corner_radius(egui::CornerRadius::same(radius))
        .shadow(glass_shadow(t, strong_shadow))
}

/// Paint a subtle "liquid glass" sheen: top highlight gradient + top refraction line + soft inner edge.
fn paint_glass_sheen(
    painter: &egui::Painter,
    rect: egui::Rect,
    t: &theme::MaterialTheme,
    radius: u8,
) {
    if !rect.is_positive() {
        return;
    }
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
    painter.rect_filled(
        strip_rect,
        egui::CornerRadius::same(radius.saturating_sub(1)),
        strip_fill,
    );

    // Top refraction line (brighter upper edge).
    let y = rect.min.y + 1.0;
    let x1 = rect.min.x + radius as f32 + 2.0;
    let x2 = rect.max.x - radius as f32 - 2.0;
    if x2 > x1 {
        painter.line_segment(
            [egui::pos2(x1, y), egui::pos2(x2, y)],
            Stroke::new(
                1.0_f32,
                theme::with_alpha(Color32::WHITE, if t.dark { 45 } else { 120 }),
            ),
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
fn paint_panel_glow(
    painter: &egui::Painter,
    rect: egui::Rect,
    t: &theme::MaterialTheme,
    radius: u8,
) {
    if !rect.is_positive() {
        return;
    }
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
    style.visuals.window_stroke =
        Stroke::new(1.0_f32, t.interactive_stroke(theme::InteractiveState::Rest));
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
    style.visuals.widgets.noninteractive.bg_stroke =
        Stroke::new(1.0_f32, t.interactive_stroke(theme::InteractiveState::Rest));
    style.visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(12);

    style.visuals.widgets.inactive.bg_fill = t.glass;
    style.visuals.widgets.inactive.weak_bg_fill = t.glass;
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, t.on_surface);
    style.visuals.widgets.inactive.bg_stroke =
        Stroke::new(1.0_f32, t.interactive_stroke(theme::InteractiveState::Rest));
    style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(12);

    style.visuals.widgets.hovered.bg_fill = t.glass_panel_hover;
    style.visuals.widgets.hovered.weak_bg_fill = t.glass_panel_hover;
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, t.on_surface);
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(
        1.0_f32,
        t.interactive_stroke(theme::InteractiveState::Hover),
    );
    style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(12);

    style.visuals.widgets.active.bg_fill = t.glass_panel_active;
    style.visuals.widgets.active.weak_bg_fill = t.glass_panel_active;
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, t.on_primary_container);
    style.visuals.widgets.active.bg_stroke = Stroke::new(
        1.0_f32,
        t.interactive_stroke(theme::InteractiveState::Active),
    );
    style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(12);

    style.visuals.widgets.open.bg_fill = t.glass_panel;
    style.visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, t.on_surface);
    style.visuals.widgets.open.bg_stroke = Stroke::new(
        1.0_f32,
        t.interactive_stroke(theme::InteractiveState::Focused),
    );

    style.spacing.item_spacing = Vec2::new(8.0, 7.0);
    style.spacing.button_padding = Vec2::new(12.0, 7.0);
    style.spacing.interact_size = Vec2::new(28.0, 28.0);
    style.spacing.indent = 16.0;

    style
        .text_styles
        .insert(egui::TextStyle::Body, FontId::proportional(font_size));
    style
        .text_styles
        .insert(egui::TextStyle::Button, FontId::proportional(font_size));
    style.text_styles.insert(
        egui::TextStyle::Small,
        FontId::proportional((font_size - 2.0).max(10.0)),
    );
    style
        .text_styles
        .insert(egui::TextStyle::Monospace, FontId::monospace(font_size));
    style.text_styles.insert(
        egui::TextStyle::Heading,
        FontId::proportional(font_size + 5.0),
    );

    ctx.set_style(style);
}

fn material_button(
    ui: &mut egui::Ui,
    text: &str,
    t: &theme::MaterialTheme,
    primary: bool,
) -> egui::Response {
    let accent = t.accent_gradient();
    let (fill, fg, stroke) = if primary {
        (t.primary_container, t.on_primary_container, accent.border)
    } else {
        (
            t.glass_fill(theme::GlassKind::Panel),
            t.on_surface,
            t.interactive_stroke(theme::InteractiveState::Rest),
        )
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
        let top_alpha = if primary {
            if t.dark {
                34
            } else {
                70
            }
        } else {
            if t.dark {
                16
            } else {
                55
            }
        };
        let gloss = if primary {
            accent.sheen
        } else {
            t.glass_sheen_top
        };
        painter.rect_filled(top, rounding, theme::with_alpha(gloss, top_alpha));

        // Specular highlight strip
        let strip = egui::Rect::from_min_max(
            egui::pos2(rect.min.x + 8.0, rect.min.y + 1.0),
            egui::pos2(
                rect.max.x - 8.0,
                rect.min.y + (rect.height() * 0.28).max(2.0),
            ),
        );
        if strip.is_positive() {
            painter.rect_filled(
                strip,
                egui::CornerRadius::same(12),
                theme::with_alpha(
                    Color32::WHITE,
                    if primary {
                        if t.dark {
                            24
                        } else {
                            80
                        }
                    } else {
                        if t.dark {
                            10
                        } else {
                            45
                        }
                    },
                ),
            );
        }

        // Top refraction line
        let y = rect.min.y + 1.0;
        let (x1, x2) = (rect.min.x + 10.0, rect.max.x - 10.0);
        if x2 > x1 {
            painter.line_segment(
                [egui::pos2(x1, y), egui::pos2(x2, y)],
                Stroke::new(
                    1.0_f32,
                    theme::with_alpha(Color32::WHITE, if t.dark { 55 } else { 140 }),
                ),
            );
        }

        // Focus/hover glow
        if resp.hovered() || resp.has_focus() {
            let ring = if primary {
                t.focus_ring()
            } else {
                t.interactive_stroke(theme::InteractiveState::Focused)
            };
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
fn project_search_worker(root: PathBuf, query: String, tx: mpsc::Sender<ProjectSearchMessage>) {
    const MAX_RESULTS: usize = 500;
    const MAX_FILE_BYTES: u64 = 1024 * 1024;
    const MAX_FILES: usize = 5000;

    let query_lower = query.to_lowercase();
    if query_lower.is_empty() {
        let _ = tx.send(ProjectSearchMessage::Done {
            searched_files: 0,
            matched_count: 0,
            truncated: false,
        });
        return;
    }

    if !root.exists() {
        let _ = tx.send(ProjectSearchMessage::Error(format!(
            "Папка проекта не найдена: {}",
            root.display()
        )));
        return;
    }
    if !root.is_dir() {
        let _ = tx.send(ProjectSearchMessage::Error(format!(
            "Путь проекта не является папкой: {}",
            root.display()
        )));
        return;
    }

    let mut stack: Vec<PathBuf> = vec![root];
    let mut searched_files: usize = 0;
    let mut matched_count: usize = 0;
    let mut truncated = false;

    while let Some(dir) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue,
        };

        let mut entries: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
        entries.sort();

        for path in entries {
            if searched_files >= MAX_FILES {
                truncated = true;
                let _ = tx.send(ProjectSearchMessage::Done {
                    searched_files,
                    matched_count,
                    truncated,
                });
                return;
            }

            let file_name = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            if file_name.is_empty() {
                continue;
            }

            let is_dir = path.is_dir();
            if is_dir {
                if should_skip_search_dir(&file_name) {
                    continue;
                }
                stack.push(path);
                continue;
            }

            if !path.is_file() {
                continue;
            }
            if should_skip_search_file(&file_name) {
                continue;
            }

            let meta = match fs::metadata(&path) {
                Ok(m) => m,
                Err(_) => continue,
            };
            if meta.len() > MAX_FILE_BYTES {
                continue;
            }

            searched_files += 1;
            if searched_files.is_multiple_of(50) {
                let _ = tx.send(ProjectSearchMessage::Progress {
                    searched_files,
                    matched_count,
                });
            }

            // Read as bytes first for binary detection.
            let bytes = match fs::read(&path) {
                Ok(b) => b,
                Err(_) => continue,
            };
            if bytes.iter().take(8192).any(|b| *b == 0) {
                continue;
            }
            let text = match String::from_utf8(bytes) {
                Ok(s) => s,
                Err(_) => continue, // skip non-utf8/binary-ish
            };

            for (line_idx, line) in text.lines().enumerate() {
                let hay_lower = line.to_lowercase();
                if let Some(byte_pos) = hay_lower.find(&query_lower) {
                    let line_no = line_idx + 1;
                    let match_char_pos = hay_lower[..byte_pos].chars().count();
                    let match_char_len = query_lower.chars().count().max(1);
                    let snippet = make_search_snippet(line, match_char_pos, match_char_len);
                    matched_count += 1;
                    let _ = tx.send(ProjectSearchMessage::Result(ProjectSearchResult {
                        path: path.clone(),
                        line: line_no,
                        snippet,
                    }));
                    if matched_count >= MAX_RESULTS {
                        truncated = true;
                        let _ = tx.send(ProjectSearchMessage::Done {
                            searched_files,
                            matched_count,
                            truncated,
                        });
                        return;
                    }
                }
            }
        }
    }

    let _ = tx.send(ProjectSearchMessage::Done {
        searched_files,
        matched_count,
        truncated,
    });
}

fn should_skip_search_dir(name: &str) -> bool {
    matches!(
        name,
        ".git"
            | "target"
            | "node_modules"
            | ".idea"
            | ".vscode"
            | "dist"
            | "build"
            | ".next"
            | ".cache"
            | "__pycache__"
    ) || name.starts_with('.')
}

fn should_skip_search_file(name: &str) -> bool {
    let lower = name.to_lowercase();
    let binary_exts = [
        ".png", ".jpg", ".jpeg", ".gif", ".bmp", ".ico", ".webp", ".pdf", ".zip", ".gz", ".7z",
        ".rar", ".exe", ".dll", ".so", ".dylib", ".bin", ".obj", ".o", ".a", ".lib", ".pdb",
        ".class", ".jar", ".ttf", ".otf", ".woff", ".woff2", ".mp3", ".mp4", ".wav", ".avi",
        ".mov",
    ];
    binary_exts.iter().any(|ext| lower.ends_with(ext))
}

fn make_search_snippet(line: &str, match_char_pos: usize, match_char_len: usize) -> String {
    let line = line.trim_end_matches(['\r', '\n']);
    let max_len = 180usize;
    let chars: Vec<char> = line.chars().collect();
    let total = chars.len();
    if total == 0 {
        return String::new();
    }

    if total <= max_len {
        return line.trim().to_string();
    }

    let match_char_pos = match_char_pos.min(total.saturating_sub(1));
    let match_char_len = match_char_len.max(1);

    let context = 50usize;
    let start = match_char_pos.saturating_sub(context);
    let end = (match_char_pos + match_char_len + context).min(total);
    let mut snippet: String = chars[start..end].iter().collect();
    if start > 0 {
        snippet = format!("…{}", snippet.trim_start());
    }
    if end < total {
        snippet = format!("{}…", snippet.trim_end());
    }
    snippet.trim().to_string()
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
    if trimmed.contains("fn main()")
        || trimmed.contains("pub struct ")
        || trimmed.contains("use std::")
    {
        return "Rust".into();
    }
    if trimmed.contains("<html") || trimmed.contains("<!DOCTYPE html") {
        return "HTML".into();
    }
    if trimmed.contains("def ") && trimmed.contains(':') && trimmed.contains("\n") {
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
    let Some(theme) = theme_set
        .themes
        .get(theme_name)
        .or_else(|| theme_set.themes.values().next())
    else {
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
    if dark {
        if theme_set.themes.contains_key("base16-ocean.dark") {
            "base16-ocean.dark"
        } else if theme_set.themes.contains_key("base16-eighties.dark") {
            "base16-eighties.dark"
        } else if theme_set.themes.contains_key("base16-mocha.dark") {
            "base16-mocha.dark"
        } else {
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

fn count_lines(text: &str) -> usize {
    if text.is_empty() {
        1
    } else {
        text.as_bytes().iter().filter(|&&b| b == b'\n').count() + 1
    }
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
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].chars().count()
}

fn char_to_byte_index(text: &str, char_idx: usize) -> usize {
    if char_idx == 0 {
        return 0;
    }
    for (count, (byte_i, _)) in text.char_indices().enumerate() {
        if count == char_idx {
            return byte_i;
        }
    }
    text.len()
}

fn char_index_from_line_col(text: &str, line: usize, col: usize) -> usize {
    let mut current_line = 1usize;
    let mut line_start_byte = 0usize;
    for (i, b) in text.bytes().enumerate() {
        if current_line == line {
            break;
        }
        if b == b'\n' {
            current_line += 1;
            line_start_byte = i + 1;
        }
    }
    if current_line < line {
        // clamp to end
        return text.chars().count();
    }
    let line_slice = &text[line_start_byte..];
    let mut col_chars = col.saturating_sub(1);
    let mut byte_in_line = 0usize;
    for (bi, ch) in line_slice.char_indices() {
        if col_chars == 0 {
            byte_in_line = bi;
            break;
        }
        if ch == '\n' {
            byte_in_line = bi;
            break;
        }
        col_chars -= 1;
        byte_in_line = bi + ch.len_utf8();
        if col_chars == 0 {
            break;
        }
    }
    // if col was beyond end of line, byte_in_line is at end of line
    let target_byte = (line_start_byte + byte_in_line).min(text.len());
    byte_to_char_index(text, target_byte)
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
            format!("Ready. Settings will be created at {}", path.display()),
        );
    }
    match fs::read_to_string(&path) {
        Ok(content) => match serde_json::from_str::<Settings>(&content) {
            Ok(settings) => (settings, format!("Settings loaded: {}", path.display())),
            Err(e) => (
                Settings::default(),
                format!("Settings parse error, using defaults: {e}"),
            ),
        },
        Err(e) => (
            Settings::default(),
            format!("Settings read error, using defaults: {e}"),
        ),
    }
}

fn save_settings(settings: &Settings) -> Result<PathBuf, String> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create settings dir {}: {e}", parent.display()))?;
    }
    let json =
        serde_json::to_string_pretty(settings).map_err(|e| format!("Serialize error: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Write error {}: {e}", path.display()))?;
    Ok(path)
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn now_human_timestamp() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("unix:{secs}")
}

fn on_off(v: bool) -> &'static str {
    if v {
        "вкл"
    } else {
        "выкл"
    }
}
