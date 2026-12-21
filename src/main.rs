mod theme;

use eframe::egui;
use egui::{Color32, FontId, RichText, Stroke, Vec2};
use rfd::FileDialog;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([960.0, 640.0])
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
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            seed_color: [122, 162, 247], // CoreIDE accent
            dark_mode: true,
            font_size: 14.0,
            line_numbers: true,
            word_wrap: false,
            tab_size: 4,
            show_sidebar: true,
            show_bottom_panel: true,
        }
    }
}

#[derive(Debug, Clone)]
struct EditorTab {
    title: String,
    path: Option<PathBuf>,
    content: String,
    dirty: bool,
    language: String,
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
        })
    }

    fn untitled(index: usize) -> Self {
        Self {
            title: format!("untitled-{index}.rs"),
            path: None,
            content: String::from("// Добро пожаловать в CoreIDE\nfn main() {\n    println!(\"Привет из CoreIDE!\");\n}\n"),
            dirty: false,
            language: "Rust".to_string(),
        }
    }
}

struct CoreIdeApp {
    settings: Settings,
    tabs: Vec<EditorTab>,
    active_tab: usize,
    status: String,
    syntax_set: SyntaxSet,
    theme_set: ThemeSet,
    show_settings: bool,
    new_file_counter: usize,
    bottom_tab: BottomTab,
    command_input: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BottomTab {
    Terminal,
    Problems,
    Output,
}

impl CoreIdeApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let syntax_set = SyntaxSet::load_defaults_newlines();
        let theme_set = ThemeSet::load_defaults();
        let mut app = Self {
            settings: Settings::default(),
            tabs: vec![EditorTab::untitled(1)],
            active_tab: 0,
            status: "Готово".to_string(),
            syntax_set,
            theme_set,
            show_settings: true,
            new_file_counter: 1,
            bottom_tab: BottomTab::Output,
            command_input: String::new(),
        };
        // Try open README if exists for nicer first impression
        if let Ok(tab) = EditorTab::from_path(PathBuf::from("README.md")) {
            app.tabs.insert(0, tab);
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
    fn active_tab_mut(&mut self) -> Option<&mut EditorTab> {
        self.tabs.get_mut(self.active_tab)
    }

    fn open_file(&mut self) {
        if let Some(path) = FileDialog::new().pick_file() {
            match EditorTab::from_path(path.clone()) {
                Ok(tab) => {
                    self.status = format!("Открыт файл: {}", path.display());
                    self.tabs.push(tab);
                    self.active_tab = self.tabs.len() - 1;
                }
                Err(e) => self.status = format!("Ошибка открытия: {e}"),
            }
        }
    }

    fn save_active(&mut self) {
        let Some(tab) = self.active_tab_mut() else { return; };
        let path = if let Some(p) = tab.path.clone() {
            p
        } else {
            let Some(p) = FileDialog::new().set_file_name(&tab.title).save_file() else {
                return;
            };
            tab.path = Some(p.clone());
            tab.title = p.file_name().and_then(|s| s.to_str()).unwrap_or("untitled").to_string();
            tab.language = detect_language(&p, &tab.content);
            p
        };
        match fs::write(&path, &tab.content) {
            Ok(_) => {
                if let Some(tab) = self.active_tab_mut() { tab.dirty = false; }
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
        if self.tabs.len() <= 1 { return; }
        self.tabs.remove(idx);
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        } else if self.active_tab > idx {
            self.active_tab -= 1;
        }
    }
}

impl eframe::App for CoreIdeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let t = self.theme();
        apply_material_style(ctx, &t, self.settings.font_size);

        // Top bar
        egui::TopBottomPanel::top("top_bar").frame(egui::Frame::new().fill(t.surface_container).inner_margin(egui::Margin::symmetric(12, 8)).stroke(Stroke::new(1.0, t.outline_variant))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("◉ CoreIDE").size(18.0).strong().color(t.primary));
                ui.add_space(12.0);
                if material_button(ui, "Новый", &t).clicked() { self.new_tab(); }
                if material_button(ui, "Открыть", &t).clicked() { self.open_file(); }
                if material_button(ui, "Сохранить", &t).clicked() { self.save_active(); }
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);
                ui.label(RichText::new("Команда:").color(t.on_surface_variant));
                let resp = ui.add(egui::TextEdit::singleline(&mut self.command_input).desired_width(260.0).hint_text("например: settings / new / open"));
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let cmd = self.command_input.trim().to_lowercase();
                    match cmd.as_str() {
                        "settings" | "настройки" => { self.show_settings = !self.show_settings; self.status = "Переключены настройки".into(); }
                        "new" | "новый" => self.new_tab(),
                        "open" | "открыть" => self.open_file(),
                        "save" | "сохранить" => self.save_active(),
                        _ => self.status = format!("Неизвестная команда: {}", self.command_input),
                    }
                    self.command_input.clear();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if material_button(ui, if self.show_settings { "Скрыть настройки" } else { "Настройки" }, &t).clicked() {
                        self.show_settings = !self.show_settings;
                    }
                    let mode_label = if self.settings.dark_mode { "Светлая тема" } else { "Тёмная тема" };
                    if material_button(ui, mode_label, &t).clicked() {
                        self.settings.dark_mode = !self.settings.dark_mode;
                    }
                });
            });
        });

        // Status bar
        egui::TopBottomPanel::bottom("status_bar").frame(egui::Frame::new().fill(t.surface_container).inner_margin(egui::Margin::symmetric(12, 6)).stroke(Stroke::new(1.0, t.outline_variant))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&self.status).color(t.on_surface_variant));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new("CoreIDE 0.1.0").color(t.on_surface_variant));
                    if let Some(tab) = self.active_tab() {
                        ui.label(RichText::new(&tab.language).color(t.primary));
                        ui.label(RichText::new(if tab.dirty { "● изменён" } else { "● сохранён" }).color(if tab.dirty { t.warn } else { t.ok }));
                    }
                });
            });
        });

        // Bottom panel
        if self.settings.show_bottom_panel {
            egui::TopBottomPanel::bottom("bottom_panel").resizable(true).default_height(180.0).frame(egui::Frame::new().fill(t.surface).inner_margin(8.0).stroke(Stroke::new(1.0, t.outline_variant))).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.bottom_tab, BottomTab::Terminal, "Терминал");
                    ui.selectable_value(&mut self.bottom_tab, BottomTab::Problems, "Проблемы");
                    ui.selectable_value(&mut self.bottom_tab, BottomTab::Output, "Вывод");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("✕").clicked() { self.settings.show_bottom_panel = false; }
                    });
                });
                ui.separator();
                match self.bottom_tab {
                    BottomTab::Terminal => {
                        ui.label(RichText::new("Встроенный терминал (прототип).").color(t.on_surface_variant));
                        ui.monospace("❯ cargo run  (запуск выполняется из среды разработки)");
                    }
                    BottomTab::Problems => {
                        ui.label(RichText::new("Проблем не обнаружено.").color(t.ok));
                    }
                    BottomTab::Output => {
                        ui.label(RichText::new("Вывод CoreIDE").strong().color(t.on_surface));
                        ui.monospace("CoreIDE запущен. Готов к редактированию.");
                        ui.monospace(format!("Тема: {} | Размер шрифта: {}", if self.settings.dark_mode {"тёмная"} else {"светлая"}, self.settings.font_size));
                    }
                }
            });
        }

        // Left side panel (settings / explorer)
        if self.settings.show_sidebar {
            egui::SidePanel::left("sidebar").resizable(true).default_width(280.0).frame(egui::Frame::new().fill(t.surface).inner_margin(10.0).stroke(Stroke::new(1.0, t.outline_variant))).show(ctx, |ui| {
                ui.heading(RichText::new("Проводник").color(t.on_surface));
                ui.label(RichText::new("Файлы проекта (текущая папка)").color(t.on_surface_variant));
                ui.add_space(6.0);
                let mut open_path: Option<PathBuf> = None;
                if let Ok(entries) = std::fs::read_dir(".") {
                    let mut items: Vec<_> = entries.flatten().collect();
                    items.sort_by_key(|e| e.file_name());
                    egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                        for entry in items.into_iter().take(60) {
                            let path = entry.path();
                            let name = entry.file_name().to_string_lossy().to_string();
                            if name.starts_with(".git") || name == "target" { continue; }
                            let is_dir = path.is_dir();
                            let label = if is_dir { format!("▸ {name}") } else { format!("  {name}") };
                            if ui.selectable_label(false, label).clicked() && !is_dir {
                                open_path = Some(path);
                            }
                        }
                    });
                }
                if let Some(path) = open_path {
                    match EditorTab::from_path(path.clone()) {
                        Ok(tab) => { self.status = format!("Открыт: {}", path.display()); self.tabs.push(tab); self.active_tab = self.tabs.len()-1; }
                        Err(e) => self.status = format!("Ошибка открытия: {e}"),
                    }
                }

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);
                if self.show_settings {
                    ui.heading(RichText::new("Настройки (Material You)").color(t.on_surface));
                    ui.add_space(6.0);
                    ui.label(RichText::new("Seed-цвет").color(t.on_surface_variant));
                    let mut rgb = self.settings.seed_color;
                    if ui.color_edit_button_srgb(&mut rgb).changed() {
                        self.settings.seed_color = rgb;
                    }
                    ui.add_space(6.0);
                    ui.checkbox(&mut self.settings.dark_mode, "Тёмная тема");
                    ui.checkbox(&mut self.settings.line_numbers, "Номера строк");
                    ui.checkbox(&mut self.settings.word_wrap, "Перенос строк");
                    ui.checkbox(&mut self.settings.show_bottom_panel, "Нижняя панель");
                    ui.add_space(6.0);
                    ui.label("Размер шрифта");
                    ui.add(egui::Slider::new(&mut self.settings.font_size, 10.0..=24.0).step_by(1.0));
                    ui.label("Размер таба (пробелы)");
                    ui.add(egui::Slider::new(&mut self.settings.tab_size, 2..=8));
                    ui.add_space(8.0);
                    ui.label(RichText::new("Стиль: Material You (тональные поверхности, скругления, акцент от seed-цвета).").small().color(t.on_surface_variant));
                } else {
                    if ui.button("Показать настройки").clicked() { self.show_settings = true; }
                }
            });
        }

        // Central editor
        egui::CentralPanel::default().frame(egui::Frame::new().fill(t.background).inner_margin(10.0)).show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                let mut to_close: Option<usize> = None;
                let mut to_activate: Option<usize> = None;
                for i in 0..self.tabs.len() {
                    let active = i == self.active_tab;
                    let title = {
                        let tab = &self.tabs[i];
                        if tab.dirty { format!("● {}", tab.title) } else { tab.title.clone() }
                    };
                    let btn = egui::Button::new(RichText::new(title).color(if active { t.on_primary_container } else { t.on_surface }))
                        .fill(if active { t.primary_container } else { t.surface_container })
                        .stroke(Stroke::new(1.0, if active { t.primary } else { t.outline_variant }))
                        .corner_radius(egui::CornerRadius::same(14));
                    if ui.add(btn).clicked() { to_activate = Some(i); }
                    if ui.small_button("×").clicked() { to_close = Some(i); }
                    ui.add_space(4.0);
                }
                if let Some(i) = to_activate { self.active_tab = i; }
                if let Some(i) = to_close { self.close_tab(i); }
            });
            ui.add_space(8.0);

            let tclone = self.theme();
            let font_size = self.settings.font_size;
            let line_numbers = self.settings.line_numbers;
            let word_wrap = self.settings.word_wrap;
            let dark = self.settings.dark_mode;
            let syntax_set = &self.syntax_set;
            let theme_set = &self.theme_set;
            let active = self.active_tab;

            let Some(tab) = self.tabs.get_mut(active) else { return; };
            ui.horizontal(|ui| {
                ui.label(RichText::new(if let Some(p) = &tab.path { p.display().to_string() } else { "(не сохранён)".into() }).small().color(tclone.on_surface_variant));
                ui.label(RichText::new(format!("Язык: {}", tab.language)).small().color(tclone.primary));
            });
            ui.add_space(6.0);

            egui::ScrollArea::both().auto_shrink([false;2]).show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    if line_numbers {
                        let line_count = tab.content.lines().count().max(1);
                        let mut nums = String::new();
                        for i in 1..=line_count { nums.push_str(&format!("{i}\n")); }
                        ui.add(egui::TextEdit::multiline(&mut nums)
                            .font(FontId::monospace(font_size))
                            .desired_width(44.0)
                            .interactive(false)
                            .frame(false)
                            .text_color(tclone.on_surface_variant));
                        ui.separator();
                    }

                    let mut layouter = |ui: &egui::Ui, text: &str, wrap_width: f32| {
                        let mut job = highlight_code(ui, syntax_set, theme_set, text, &tab.language, font_size, dark);
                        if word_wrap { job.wrap.max_width = wrap_width; } else { job.wrap.max_width = f32::INFINITY; }
                        ui.fonts(|f| f.layout_job(job))
                    };

                    let prev = tab.content.clone();
                    let response = ui.add(
                        egui::TextEdit::multiline(&mut tab.content)
                            .font(FontId::monospace(font_size))
                            .code_editor()
                            .desired_width(f32::INFINITY)
                            .desired_rows(28)
                            .lock_focus(true)
                            .layouter(&mut layouter)
                    );
                    if response.changed() && tab.content != prev {
                        tab.dirty = true;
                    }
                });
            });
        });
    }
}

fn apply_material_style(ctx: &egui::Context, t: &theme::MaterialTheme, font_size: f32) {
    let mut style = (*ctx.style()).clone();
    style.visuals.dark_mode = t.dark;
    style.visuals.override_text_color = Some(t.on_surface);
    style.visuals.panel_fill = t.surface;
    style.visuals.window_fill = t.surface_container;
    style.visuals.extreme_bg_color = t.surface_container_low;
    style.visuals.faint_bg_color = t.surface_container;
    style.visuals.code_bg_color = t.surface_container_low;
    style.visuals.selection.bg_fill = t.primary_container;
    style.visuals.selection.stroke = Stroke::new(1.0, t.primary);
    style.visuals.widgets.noninteractive.bg_fill = t.surface;
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, t.on_surface);
    style.visuals.widgets.inactive.bg_fill = t.surface_container_high;
    style.visuals.widgets.inactive.weak_bg_fill = t.surface_container_high;
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, t.on_surface);
    style.visuals.widgets.hovered.bg_fill = t.secondary_container;
    style.visuals.widgets.hovered.weak_bg_fill = t.secondary_container;
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, t.on_secondary_container);
    style.visuals.widgets.active.bg_fill = t.primary_container;
    style.visuals.widgets.active.weak_bg_fill = t.primary_container;
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, t.on_primary_container);
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(12.0, 7.0);
    style.text_styles.insert(egui::TextStyle::Body, FontId::proportional(font_size));
    style.text_styles.insert(egui::TextStyle::Button, FontId::proportional(font_size));
    style.text_styles.insert(egui::TextStyle::Monospace, FontId::monospace(font_size));
    style.text_styles.insert(egui::TextStyle::Heading, FontId::proportional(font_size + 4.0));
    ctx.set_style(style);
}

fn material_button(ui: &mut egui::Ui, text: &str, t: &theme::MaterialTheme) -> egui::Response {
    let btn = egui::Button::new(RichText::new(text).color(t.on_secondary_container))
        .fill(t.secondary_container)
        .stroke(Stroke::new(1.0, t.outline_variant))
        .corner_radius(egui::CornerRadius::same(18));
    ui.add(btn)
}

fn detect_language(path: &PathBuf, content: &str) -> String {
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
    match ext.as_str() {
        "rs" => "Rust".into(),
        "toml" => "TOML".into(),
        "json" => "JSON".into(),
        "md" => "Markdown".into(),
        "js" => "JavaScript".into(),
        "ts" => "TypeScript".into(),
        "py" => "Python".into(),
        "html" => "HTML".into(),
        "css" => "CSS".into(),
        "yml" | "yaml" => "YAML".into(),
        _ => {
            if content.starts_with('{') { "JSON".into() } else { "Plain Text".into() }
        }
    }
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
        .unwrap_or_else(|| syntax_set.find_syntax_plain_text());

    let theme_name = if dark { "base16-ocean.dark" } else { "InspiredGitHub" };
    let theme = theme_set.themes.get(theme_name)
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
            if style.font_style.contains(FontStyle::BOLD) { fmt.background = Color32::TRANSPARENT; }
            if style.font_style.contains(FontStyle::ITALIC) { fmt.italics = true; }
            if style.font_style.contains(FontStyle::UNDERLINE) { fmt.underline = Stroke::new(1.0, color); }
            job.append(part, 0.0, fmt);
        }
    }

    if text.is_empty() {
        job.append("", 0.0, egui::TextFormat { font_id: FontId::monospace(font_size), color: ui.visuals().text_color(), ..Default::default() });
    }

    job
}
