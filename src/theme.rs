use eframe::egui::Color32;

/// Material-inspired тема CoreIDE.
///
/// Цели:
/// - Material You-подобные тональные роли, выводимые из seed-цвета
/// - "Liquid Glass" поверхности (мягкая полупрозрачность, тонкие блики)
/// - Стабильный API для существующего UI (`MaterialTheme::from_seed`, существующие поля)
/// - Дополнительные токены/хелперы для будущей UI-работы
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct MaterialTheme {
    /// Тёмная ли тема.
    pub dark: bool,

    // Core roles
    /// Основной акцентный цвет.
    pub primary: Color32,
    /// Цвет контента на primary.
    pub on_primary: Color32,
    /// Цвет контента на primary_container.
    pub on_primary_container: Color32,
    /// Контейнерный вариант primary.
    pub primary_container: Color32,
    /// Вторичный акцентный цвет.
    pub secondary: Color32,
    /// Цвет контента на secondary.
    pub on_secondary: Color32,
    /// Контейнерный вариант secondary.
    pub secondary_container: Color32,
    /// Цвет контента на secondary_container.
    pub on_secondary_container: Color32,
    /// Третичный акцентный цвет.
    pub tertiary: Color32,
    /// Цвет контента на tertiary.
    pub on_tertiary: Color32,
    /// Контейнерный вариант tertiary.
    pub tertiary_container: Color32,
    /// Цвет контента на tertiary_container.
    pub on_tertiary_container: Color32,

    // Surfaces / neutrals
    /// Фон приложения (самый нижний слой).
    pub background: Color32,
    /// Базовая поверхность.
    pub surface: Color32,
    /// Затемнённая поверхность.
    pub surface_dim: Color32,
    /// Осветлённая поверхность.
    pub surface_bright: Color32,
    /// Самый низкий контейнер поверхности.
    pub surface_container_lowest: Color32,
    /// Низкий контейнер поверхности.
    pub surface_container_low: Color32,
    /// Стандартный контейнер поверхности.
    pub surface_container: Color32,
    /// Высокий контейнер поверхности.
    pub surface_container_high: Color32,
    /// Самый высокий контейнер поверхности.
    pub surface_container_highest: Color32,
    /// Основной цвет текста/иконок на поверхности.
    pub on_surface: Color32,
    /// Вторичный цвет текста/иконок на поверхности.
    pub on_surface_variant: Color32,
    /// Контур/граница.
    pub outline: Color32,
    /// Вариант контура/границы.
    pub outline_variant: Color32,
    /// Оттенок поверхности от primary.
    pub surface_tint: Color32,

    // Inverse / overlay
    /// Инверсная поверхность.
    pub inverse_surface: Color32,
    /// Контент на инверсной поверхности.
    pub inverse_on_surface: Color32,
    /// Инверсный primary.
    pub inverse_primary: Color32,
    /// Затемнение (scrim) для модальных оверлеев.
    pub scrim: Color32,
    /// Базовый цвет тени.
    pub shadow: Color32,

    // Glass / liquid surfaces
    /// Базовая стеклянная поверхность.
    pub glass: Color32,
    /// Граница стеклянной поверхности.
    pub glass_border: Color32,
    /// Блик на стеклянной поверхности.
    pub glass_highlight: Color32,
    /// Тень стеклянной поверхности.
    pub glass_shadow: Color32,
    /// Стеклянная панель.
    pub glass_panel: Color32,
    /// Стеклянная панель в hover-состоянии.
    pub glass_panel_hover: Color32,
    /// Стеклянная панель в активном состоянии.
    pub glass_panel_active: Color32,
    /// Card-level стекло (между panel и modal по акценту).
    pub glass_card: Color32,
    /// Modal/dialog стекло (самый плотный/приподнятый слой).
    pub glass_modal: Color32,
    /// Верхний оттенок блика для стеклянного градиента.
    pub glass_sheen_top: Color32,
    /// Нижний оттенок блика для стеклянного градиента.
    pub glass_sheen_bottom: Color32,
    /// Мягкое внутреннее свечение для активных/фокусных элементов.
    pub glass_inner_glow: Color32,
    /// Мягкая внешняя тень для панелей/карточек.
    pub shadow_soft: Color32,
    /// Более сильная внешняя тень для поповеров/модалок.
    pub shadow_strong: Color32,

    // Accent gradient stops (for primary buttons / accent surfaces)
    /// Верхняя точка акцентного градиента.
    pub accent_gradient_top: Color32,
    /// Нижняя точка акцентного градиента.
    pub accent_gradient_bottom: Color32,

    // Semantic status
    /// Цвет успеха.
    pub ok: Color32,
    /// Контент на цвете успеха.
    pub on_ok: Color32,
    /// Контейнерный цвет успеха.
    pub ok_container: Color32,
    /// Цвет предупреждения.
    pub warn: Color32,
    /// Контент на цвете предупреждения.
    pub on_warn: Color32,
    /// Контейнерный цвет предупреждения.
    pub warn_container: Color32,
    /// Цвет ошибки.
    pub error: Color32,
    /// Контент на цвете ошибки.
    pub on_error: Color32,
    /// Контейнерный цвет ошибки.
    pub error_container: Color32,
    /// Цвет информации (info).
    pub info: Color32,
    /// Контент на цвете информации.
    pub on_info: Color32,
    /// Контейнерный цвет информации.
    pub info_container: Color32,
    /// Цвет состояния "выполняется/запущено" (build/run).
    pub running: Color32,
    /// Контент на цвете running.
    pub on_running: Color32,
    /// Контейнерный цвет running.
    pub running_container: Color32,
    /// Нейтральный цвет для бейджей/меток.
    pub neutral: Color32,
    /// Контент на нейтральном цвете.
    pub on_neutral: Color32,
    /// Контейнерный нейтральный цвет для бейджей/меток.
    pub neutral_container: Color32,

    // State layers (for hover/focus/pressed overlays)
    /// Оверлей состояния hover.
    pub state_hover: Color32,
    /// Оверлей состояния pressed.
    pub state_pressed: Color32,
    /// Оверлей/цвет состояния focus.
    pub state_focus: Color32,
    /// Оверлей состояния dragged.
    pub state_dragged: Color32,
    /// Оверлей состояния selected.
    pub state_selected: Color32,
    /// Фон disabled-контролов.
    pub disabled_container: Color32,
    /// Контент disabled-контролов.
    pub disabled_content: Color32,

    // --- Кэшированные значения hot-path (вычисляются один раз в from_seed) ---
    glass_fill_sidebar_cache: Color32,
    glass_fill_panel_cache: Color32,
    glass_fill_popover_cache: Color32,
    glass_fill_modal_cache: Color32,
    glass_gradient_sidebar_cache: GlassGradient,
    glass_gradient_panel_cache: GlassGradient,
    glass_gradient_popover_cache: GlassGradient,
    glass_gradient_modal_cache: GlassGradient,
    glass_style_sidebar_cache: GlassStyle,
    glass_style_panel_cache: GlassStyle,
    glass_style_popover_cache: GlassStyle,
    glass_style_modal_cache: GlassStyle,
    accent_gradient_cache: AccentGradient,
    accent_gradient_subtle_cache: AccentGradient,
    shadow_panel_cache: ShadowSpec,
    shadow_popover_cache: ShadowSpec,
    shadow_modal_cache: ShadowSpec,
    focus_ring_cache: Color32,
    focus_ring_subtle_cache: Color32,
    focus_ring_strong_cache: Color32,
    stroke_rest_cache: Color32,
    stroke_hover_cache: Color32,
    stroke_active_cache: Color32,
    stroke_disabled_cache: Color32,
    inner_glow_cache: Color32,
    inner_glow_emphasized_cache: Color32,
}

#[allow(dead_code)]
impl MaterialTheme {
    /// Построить тему из seed-цвета и режима (dark/light).
    pub fn from_seed(seed: [u8; 3], dark: bool) -> Self {
        let seed = Color32::from_rgb(seed[0], seed[1], seed[2]);
        let (h, s, _l) = rgb_to_hsl(seed);
        // Calm, instrumental palette: restrained chroma, clear tonal steps.
        let sat = (s * 0.72).clamp(0.18, 0.72);

        // Tonal anchors (Material You-ish). Tuned for IDE contrast and low glare.
        let primary = if dark {
            hsl_to_rgb(h, (sat * 0.82).clamp(0.16, 0.58), 0.72)
        } else {
            hsl_to_rgb(h, (sat * 0.90).clamp(0.22, 0.68), 0.42)
        };
        let on_primary = if dark {
            hsl_to_rgb(h, (sat * 0.35).clamp(0.06, 0.40), 0.14)
        } else {
            Color32::from_rgb(252, 253, 255)
        };
        let primary_container = if dark {
            hsl_to_rgb(h, (sat * 0.52).clamp(0.12, 0.52), 0.30)
        } else {
            hsl_to_rgb(h, (sat * 0.42).clamp(0.10, 0.50), 0.90)
        };
        let on_primary_container = if dark {
            hsl_to_rgb(h, (sat * 0.22).clamp(0.04, 0.38), 0.93)
        } else {
            hsl_to_rgb(h, (sat * 0.48).clamp(0.10, 0.56), 0.16)
        };

        let secondary_h = (h + 24.0) % 360.0;
        let secondary = if dark {
            hsl_to_rgb(secondary_h, 0.18, 0.74)
        } else {
            hsl_to_rgb(secondary_h, 0.20, 0.42)
        };
        let on_secondary = if dark {
            hsl_to_rgb(secondary_h, 0.12, 0.16)
        } else {
            Color32::from_rgb(250, 251, 253)
        };
        let secondary_container = if dark {
            hsl_to_rgb(secondary_h, 0.14, 0.28)
        } else {
            hsl_to_rgb(secondary_h, 0.16, 0.90)
        };
        let on_secondary_container = if dark {
            hsl_to_rgb(secondary_h, 0.10, 0.92)
        } else {
            hsl_to_rgb(secondary_h, 0.16, 0.18)
        };

        let tertiary_h = (h + 72.0) % 360.0;
        let tertiary = if dark {
            hsl_to_rgb(tertiary_h, 0.22, 0.74)
        } else {
            hsl_to_rgb(tertiary_h, 0.24, 0.42)
        };
        let tertiary_container = if dark {
            hsl_to_rgb(tertiary_h, 0.16, 0.28)
        } else {
            hsl_to_rgb(tertiary_h, 0.18, 0.90)
        };
        let on_tertiary = if dark {
            hsl_to_rgb(tertiary_h, 0.12, 0.16)
        } else {
            Color32::from_rgb(250, 251, 253)
        };
        let on_tertiary_container = if dark {
            hsl_to_rgb(tertiary_h, 0.10, 0.92)
        } else {
            hsl_to_rgb(tertiary_h, 0.16, 0.18)
        };

        // Neutral / neutral-variant surfaces.
        // Low chroma keeps the UI instrumental and avoids the "neon AI" tint.
        let neutral_h = h;
        let neutral_chroma = if dark { 0.035 } else { 0.045 };
        let nv_chroma = if dark { 0.050 } else { 0.060 };

        let background = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.082)
        } else {
            hsl_to_rgb(neutral_h, neutral_chroma * 0.8, 0.985)
        };
        let surface_dim = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.102)
        } else {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.936)
        };
        let surface = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.122)
        } else {
            hsl_to_rgb(neutral_h, neutral_chroma * 0.9, 0.975)
        };
        let surface_bright = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.186)
        } else {
            hsl_to_rgb(neutral_h, neutral_chroma * 0.6, 0.996)
        };
        let surface_container_lowest = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.064)
        } else {
            Color32::from_rgb(255, 255, 255)
        };
        let surface_container_low = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.142)
        } else {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.962)
        };
        let surface_container = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.168)
        } else {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.948)
        };
        let surface_container_high = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.202)
        } else {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.928)
        };
        let surface_container_highest = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.238)
        } else {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.904)
        };

        let on_surface = if dark {
            Color32::from_rgb(236, 239, 244)
        } else {
            Color32::from_rgb(28, 32, 38)
        };
        let on_surface_variant = if dark {
            Color32::from_rgb(200, 206, 216)
        } else {
            Color32::from_rgb(74, 80, 92)
        };
        let outline = if dark {
            hsl_to_rgb(neutral_h, nv_chroma * 0.70, 0.62)
        } else {
            hsl_to_rgb(neutral_h, nv_chroma * 0.70, 0.54)
        };
        let outline_variant = if dark {
            hsl_to_rgb(neutral_h, nv_chroma, 0.40)
        } else {
            hsl_to_rgb(neutral_h, nv_chroma * 0.80, 0.78)
        };

        let surface_tint = primary;

        let inverse_surface = if dark {
            hsl_to_rgb(neutral_h, 0.04, 0.92)
        } else {
            hsl_to_rgb(neutral_h, 0.05, 0.20)
        };
        let inverse_on_surface = if dark {
            hsl_to_rgb(neutral_h, 0.04, 0.20)
        } else {
            hsl_to_rgb(neutral_h, 0.03, 0.96)
        };
        let inverse_primary = if dark {
            hsl_to_rgb(h, (sat * 0.70).clamp(0.16, 0.62), 0.44)
        } else {
            hsl_to_rgb(h, (sat * 0.62).clamp(0.16, 0.60), 0.78)
        };

        let scrim = Color32::from_rgba_unmultiplied(0, 0, 0, if dark { 140 } else { 90 });
        let shadow = Color32::from_rgba_unmultiplied(0, 0, 0, if dark { 150 } else { 58 });

        // Liquid glass: translucent-tinted layers with a soft border/highlight.
        // Egui has no backdrop blur, so we simulate depth with layered alpha + tint.
        let glass_tint = if dark {
            mix(surface_container_high, primary, 0.05)
        } else {
            mix(surface_container_high, primary, 0.035)
        };
        let glass = with_alpha(glass_tint, if dark { 188 } else { 206 });
        let glass_border = if dark {
            with_alpha(mix(outline_variant, primary, 0.18), 132)
        } else {
            with_alpha(mix(outline_variant, primary, 0.14), 160)
        };
        let glass_highlight = if dark {
            Color32::from_rgba_unmultiplied(255, 255, 255, 20)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 140)
        };
        let glass_shadow = if dark {
            Color32::from_rgba_unmultiplied(0, 0, 0, 76)
        } else {
            Color32::from_rgba_unmultiplied(24, 28, 36, 24)
        };
        let glass_panel = with_alpha(
            mix(
                surface_container_high,
                glass_tint,
                if dark { 0.30 } else { 0.40 },
            ),
            if dark { 202 } else { 220 },
        );
        let glass_panel_hover = with_alpha(
            mix(glass_panel, primary, if dark { 0.08 } else { 0.05 }),
            if dark { 220 } else { 232 },
        );
        let glass_panel_active = with_alpha(
            mix(glass_panel, primary, if dark { 0.14 } else { 0.09 }),
            if dark { 236 } else { 242 },
        );

        // Multi-layer glass stack (window -> panel -> card -> modal).
        let glass_card = with_alpha(
            mix(
                glass_panel,
                surface_container_highest,
                if dark { 0.22 } else { 0.18 },
            ),
            if dark { 214 } else { 228 },
        );
        let glass_modal = with_alpha(
            mix(
                surface_container_high,
                background,
                if dark { 0.14 } else { 0.10 },
            ),
            242,
        );
        let glass_sheen_top = if dark {
            Color32::from_rgba_unmultiplied(255, 255, 255, 26)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 150)
        };
        let glass_sheen_bottom = if dark {
            Color32::from_rgba_unmultiplied(0, 0, 0, 34)
        } else {
            Color32::from_rgba_unmultiplied(40, 48, 64, 12)
        };
        let glass_inner_glow = if dark {
            with_alpha(mix(primary, Color32::from_rgb(255, 255, 255), 0.25), 28)
        } else {
            with_alpha(mix(primary, Color32::from_rgb(255, 255, 255), 0.35), 34)
        };
        let shadow_soft = if dark {
            Color32::from_rgba_unmultiplied(0, 0, 0, 72)
        } else {
            Color32::from_rgba_unmultiplied(24, 28, 36, 22)
        };
        let shadow_strong = if dark {
            Color32::from_rgba_unmultiplied(0, 0, 0, 128)
        } else {
            Color32::from_rgba_unmultiplied(20, 24, 32, 40)
        };

        // Accent "specular" gradient for primary buttons.
        let accent_gradient_top = if dark {
            mix(primary_container, Color32::from_rgb(255, 255, 255), 0.16)
        } else {
            mix(primary_container, Color32::from_rgb(255, 255, 255), 0.28)
        };
        let accent_gradient_bottom = if dark {
            mix(primary_container, primary, 0.22)
        } else {
            mix(primary_container, primary, 0.12)
        };

        // Status roles with containers (readable in both themes).
        let ok = if dark {
            Color32::from_rgb(134, 196, 156)
        } else {
            Color32::from_rgb(40, 116, 74)
        };
        let on_ok = if dark {
            Color32::from_rgb(14, 42, 27)
        } else {
            Color32::from_rgb(248, 252, 249)
        };
        let ok_container = if dark {
            Color32::from_rgb(34, 72, 52)
        } else {
            Color32::from_rgb(220, 244, 230)
        };

        let warn = if dark {
            Color32::from_rgb(232, 196, 132)
        } else {
            Color32::from_rgb(138, 94, 18)
        };
        let on_warn = if dark {
            Color32::from_rgb(52, 37, 12)
        } else {
            Color32::from_rgb(255, 252, 246)
        };
        let warn_container = if dark {
            Color32::from_rgb(78, 60, 30)
        } else {
            Color32::from_rgb(250, 239, 214)
        };

        let error = if dark {
            Color32::from_rgb(242, 146, 140)
        } else {
            Color32::from_rgb(176, 58, 56)
        };
        let on_error = if dark {
            Color32::from_rgb(62, 18, 18)
        } else {
            Color32::from_rgb(255, 250, 249)
        };
        let error_container = if dark {
            Color32::from_rgb(92, 42, 42)
        } else {
            Color32::from_rgb(252, 228, 226)
        };

        let info = if dark {
            Color32::from_rgb(142, 200, 238)
        } else {
            Color32::from_rgb(28, 102, 158)
        };
        let on_info = if dark {
            Color32::from_rgb(10, 38, 58)
        } else {
            Color32::from_rgb(248, 252, 255)
        };
        let info_container = if dark {
            Color32::from_rgb(36, 70, 98)
        } else {
            Color32::from_rgb(220, 238, 250)
        };

        let running = if dark {
            Color32::from_rgb(150, 190, 255)
        } else {
            Color32::from_rgb(40, 92, 168)
        };
        let on_running = if dark {
            Color32::from_rgb(14, 34, 72)
        } else {
            Color32::from_rgb(248, 250, 255)
        };
        let running_container = if dark {
            Color32::from_rgb(44, 66, 110)
        } else {
            Color32::from_rgb(224, 234, 252)
        };

        let neutral = if dark {
            Color32::from_rgb(188, 194, 204)
        } else {
            Color32::from_rgb(88, 94, 104)
        };
        let on_neutral = if dark {
            Color32::from_rgb(34, 38, 44)
        } else {
            Color32::from_rgb(250, 251, 252)
        };
        let neutral_container = if dark {
            Color32::from_rgb(62, 68, 78)
        } else {
            Color32::from_rgb(236, 238, 242)
        };

        // State layers (used as overlays/fills depending on widget).
        let state_base = if dark {
            mix(Color32::from_rgb(255, 255, 255), primary, 0.08)
        } else {
            mix(primary, on_surface, 0.10)
        };
        let state_hover = with_alpha(state_base, if dark { 18 } else { 16 });
        let state_pressed = with_alpha(state_base, if dark { 32 } else { 28 });
        let state_focus = with_alpha(primary, if dark { 52 } else { 42 });
        let state_dragged = with_alpha(state_base, if dark { 28 } else { 24 });
        let state_selected = with_alpha(primary, if dark { 56 } else { 46 });

        // Disabled: muted but still legible (WCAG exempts inactive controls,
        // but we keep them discernible on glass/surface layers).
        let disabled_container = with_alpha(on_surface, if dark { 24 } else { 20 });
        let disabled_content = with_alpha(on_surface, if dark { 168 } else { 158 });

        let glass_fill_sidebar_cache = with_alpha(glass_panel, if dark { 184 } else { 214 });
        let glass_fill_panel_cache = glass_panel;
        let glass_fill_popover_cache = with_alpha(
            mix(glass_panel, surface_container_highest, 0.24),
            if dark { 228 } else { 236 },
        );
        let glass_fill_modal_cache = glass_modal;

        let make_gradient = |base: Color32| -> GlassGradient {
            let top = mix(glass_sheen_top, base, if dark { 0.72 } else { 0.55 });
            let bottom = mix(glass_sheen_bottom, base, if dark { 0.78 } else { 0.86 });
            let edge = with_alpha(
                mix(Color32::from_rgb(255, 255, 255), glass_highlight, 0.35),
                if dark { 34 } else { 150 },
            );
            GlassGradient { top, bottom, edge }
        };

        let glass_gradient_sidebar_cache = make_gradient(glass_fill_sidebar_cache);
        let glass_gradient_panel_cache = make_gradient(glass_fill_panel_cache);
        let glass_gradient_popover_cache = make_gradient(glass_fill_popover_cache);
        let glass_gradient_modal_cache = make_gradient(glass_fill_modal_cache);

        let glass_style_sidebar_cache = GlassStyle {
            fill: glass_fill_sidebar_cache,
            stroke: glass_border,
            highlight: glass_highlight,
            shadow: glass_shadow,
            radius: UiTokens::RADIUS.lg,
        };
        let glass_style_panel_cache = GlassStyle {
            fill: glass_fill_panel_cache,
            stroke: glass_border,
            highlight: glass_highlight,
            shadow: glass_shadow,
            radius: UiTokens::RADIUS.lg,
        };
        let glass_style_popover_cache = GlassStyle {
            fill: glass_fill_popover_cache,
            stroke: with_alpha(mix(glass_border, primary, 0.10), 132),
            highlight: with_alpha(glass_highlight, if dark { 24 } else { 185 }),
            shadow,
            radius: UiTokens::RADIUS.xl,
        };
        let glass_style_modal_cache = GlassStyle {
            fill: glass_fill_modal_cache,
            stroke: with_alpha(outline_variant, if dark { 210 } else { 225 }),
            highlight: with_alpha(glass_highlight, if dark { 18 } else { 160 }),
            shadow,
            radius: UiTokens::RADIUS.xl,
        };

        let accent_gradient_cache = AccentGradient {
            top: accent_gradient_top,
            bottom: accent_gradient_bottom,
            sheen: with_alpha(Color32::from_rgb(255, 255, 255), if dark { 34 } else { 96 }),
            border: with_alpha(
                mix(primary, Color32::from_rgb(255, 255, 255), 0.25),
                if dark { 120 } else { 150 },
            ),
        };

        let subtle_top = mix(glass_panel, primary, if dark { 0.10 } else { 0.06 });
        let subtle_bottom = mix(glass_panel, primary, if dark { 0.18 } else { 0.10 });
        let accent_gradient_subtle_cache = AccentGradient {
            top: with_alpha(subtle_top, if dark { 220 } else { 236 }),
            bottom: with_alpha(subtle_bottom, if dark { 235 } else { 244 }),
            sheen: with_alpha(Color32::from_rgb(255, 255, 255), if dark { 18 } else { 70 }),
            border: with_alpha(
                mix(glass_border, primary, 0.20),
                if dark { 120 } else { 140 },
            ),
        };

        let shadow_panel_cache = ShadowSpec {
            color: shadow_soft,
            blur: 18,
            spread: 0,
            offset_y: 8,
        };
        let shadow_popover_cache = ShadowSpec {
            color: shadow_strong,
            blur: 28,
            spread: 0,
            offset_y: 14,
        };
        let shadow_modal_cache = ShadowSpec {
            color: with_alpha(shadow_strong, if dark { 150 } else { 56 }),
            blur: 36,
            spread: 0,
            offset_y: 18,
        };

        let focus_ring_cache = with_alpha(primary, if dark { 220 } else { 200 });
        let focus_ring_subtle_cache = with_alpha(primary, if dark { 160 } else { 145 });
        let focus_ring_strong_cache = with_alpha(
            mix(primary, on_surface, if dark { 0.10 } else { 0.05 }),
            245,
        );

        let stroke_rest_cache = glass_border;
        let stroke_hover_cache = with_alpha(
            mix(glass_border, primary, 0.35),
            if dark { 150 } else { 165 },
        );
        let stroke_active_cache = with_alpha(
            mix(primary, glass_highlight, 0.20),
            if dark { 170 } else { 150 },
        );
        let stroke_disabled_cache = with_alpha(outline_variant, if dark { 90 } else { 120 });

        let inner_glow_cache = glass_inner_glow;
        let inner_glow_emphasized_cache = with_alpha(
            mix(
                primary,
                Color32::from_rgb(255, 255, 255),
                if dark { 0.18 } else { 0.28 },
            ),
            if dark { 42 } else { 48 },
        );

        Self {
            dark,
            primary,
            on_primary,
            on_primary_container,
            primary_container,
            secondary,
            on_secondary,
            secondary_container,
            on_secondary_container,
            tertiary,
            on_tertiary,
            tertiary_container,
            on_tertiary_container,
            background,
            surface,
            surface_dim,
            surface_bright,
            surface_container_lowest,
            surface_container_low,
            surface_container,
            surface_container_high,
            surface_container_highest,
            on_surface,
            on_surface_variant,
            outline,
            outline_variant,
            surface_tint,
            inverse_surface,
            inverse_on_surface,
            inverse_primary,
            scrim,
            shadow,
            glass,
            glass_border,
            glass_highlight,
            glass_shadow,
            glass_panel,
            glass_panel_hover,
            glass_panel_active,
            glass_card,
            glass_modal,
            glass_sheen_top,
            glass_sheen_bottom,
            glass_inner_glow,
            shadow_soft,
            shadow_strong,
            accent_gradient_top,
            accent_gradient_bottom,
            ok,
            on_ok,
            ok_container,
            warn,
            on_warn,
            warn_container,
            error,
            on_error,
            error_container,
            info,
            on_info,
            info_container,
            running,
            on_running,
            running_container,
            neutral,
            on_neutral,
            neutral_container,
            state_hover,
            state_pressed,
            state_focus,
            state_dragged,
            state_selected,
            disabled_container,
            disabled_content,
            glass_fill_sidebar_cache,
            glass_fill_panel_cache,
            glass_fill_popover_cache,
            glass_fill_modal_cache,
            glass_gradient_sidebar_cache,
            glass_gradient_panel_cache,
            glass_gradient_popover_cache,
            glass_gradient_modal_cache,
            glass_style_sidebar_cache,
            glass_style_panel_cache,
            glass_style_popover_cache,
            glass_style_modal_cache,
            accent_gradient_cache,
            accent_gradient_subtle_cache,
            shadow_panel_cache,
            shadow_popover_cache,
            shadow_modal_cache,
            focus_ring_cache,
            focus_ring_subtle_cache,
            focus_ring_strong_cache,
            stroke_rest_cache,
            stroke_hover_cache,
            stroke_active_cache,
            stroke_disabled_cache,
            inner_glow_cache,
            inner_glow_emphasized_cache,
        }
    }
    /// Дефолтный seed CoreIDE (спокойный синий).
    pub fn coreide_default(dark: bool) -> Self {
        Self::from_seed([122, 162, 247], dark)
    }

    /// Цвет поверхности по уровню/роли. Удобно для консистентной слоистости.
    pub fn surface_level(&self, level: SurfaceLevel) -> Color32 {
        match level {
            SurfaceLevel::App => self.background,
            SurfaceLevel::Base => self.surface,
            SurfaceLevel::Sunken => self.surface_container_lowest,
            SurfaceLevel::ContainerLow => self.surface_container_low,
            SurfaceLevel::Container => self.surface_container,
            SurfaceLevel::ContainerHigh => self.surface_container_high,
            SurfaceLevel::ContainerHighest => self.surface_container_highest,
            SurfaceLevel::Overlay => self.glass_panel,
        }
    }

    /// Мягкая граница для поверхности; для приподнятого стекла — чуть сильнее.
    pub fn border_for(&self, level: SurfaceLevel) -> Color32 {
        match level {
            SurfaceLevel::Overlay => self.glass_border,
            SurfaceLevel::ContainerHigh | SurfaceLevel::ContainerHighest => {
                with_alpha(self.outline_variant, if self.dark { 210 } else { 225 })
            }
            _ => with_alpha(self.outline_variant, if self.dark { 175 } else { 205 }),
        }
    }

    /// Цвет state-оверлея по типу состояния.
    pub fn state(&self, kind: StateKind) -> Color32 {
        match kind {
            StateKind::Hover => self.state_hover,
            StateKind::Pressed => self.state_pressed,
            StateKind::Focus => self.state_focus,
            StateKind::Dragged => self.state_dragged,
            StateKind::Selected => self.state_selected,
            StateKind::Disabled => self.disabled_container,
        }
    }

    /// Выбрать читаемый foreground для сплошного фона.
    pub fn on_color(&self, bg: Color32) -> Color32 {
        contrasting_on(
            bg,
            self.on_surface,
            if self.dark {
                Color32::from_rgb(18, 20, 24)
            } else {
                Color32::from_rgb(248, 250, 252)
            },
        )
    }

    /// Основной цвет текста для стеклянного слоя (с учётом эффективного фона).
    pub fn on_glass(&self, kind: GlassKind) -> Color32 {
        let bg = self.effective_glass_bg(kind);
        let preferred = self.on_surface;
        if contrast_ratio(preferred, bg) >= 4.5 {
            preferred
        } else {
            self.on_color(bg)
        }
    }

    /// Вторичный/приглушённый цвет текста для стеклянного слоя.
    pub fn on_glass_variant(&self, kind: GlassKind) -> Color32 {
        let bg = self.effective_glass_bg(kind);
        let preferred = self.on_surface_variant;
        if contrast_ratio(preferred, bg) >= 3.8 {
            return preferred;
        }
        // Fall back to a mix toward on_surface that preserves hierarchy but improves contrast.
        let stronger = mix(self.on_surface_variant, self.on_surface, 0.45);
        if contrast_ratio(stronger, bg) >= 3.8 {
            stronger
        } else {
            self.on_color(bg)
        }
    }

    /// Приблизительный эффективный непрозрачный фон стеклянного слоя.
    /// Полезно для проверок контраста (токены стекла полупрозрачны).
    pub fn effective_glass_bg(&self, kind: GlassKind) -> Color32 {
        let behind = match kind {
            GlassKind::Sidebar | GlassKind::Panel => self.surface_container,
            GlassKind::Popover => self.surface_container_high,
            GlassKind::Modal => self.surface_container_low,
        };
        composite_over(self.glass_fill(kind), behind)
    }

    /// Готовый пресет стиля стекла для панелей/поповеров.
    pub fn glass_style(&self, kind: GlassKind) -> GlassStyle {
        match kind {
            GlassKind::Sidebar => self.glass_style_sidebar_cache,
            GlassKind::Panel => self.glass_style_panel_cache,
            GlassKind::Popover => self.glass_style_popover_cache,
            GlassKind::Modal => self.glass_style_modal_cache,
        }
    }

    /// Рекомендуемая палитра акцентов для графиков/бейджей/акцентов.
    pub fn accent_palette(&self) -> [Color32; 6] {
        [
            self.primary,
            self.secondary,
            self.tertiary,
            self.ok,
            self.warn,
            self.error,
        ]
    }

    /// Цвет контента для семантических статусных заливок.
    pub fn on_status(&self, kind: StatusKind) -> Color32 {
        match kind {
            StatusKind::Ok => self.on_ok,
            StatusKind::Warn => self.on_warn,
            StatusKind::Error => self.on_error,
        }
    }

    /// Базовый семантический цвет статуса (для иконок/текста на нейтральных поверхностях).
    pub fn status_color(&self, kind: StatusKind) -> Color32 {
        match kind {
            StatusKind::Ok => self.ok,
            StatusKind::Warn => self.warn,
            StatusKind::Error => self.error,
        }
    }

    /// Контейнерная заливка для семантических статусов.
    pub fn status_container(&self, kind: StatusKind) -> Color32 {
        match kind {
            StatusKind::Ok => self.ok_container,
            StatusKind::Warn => self.warn_container,
            StatusKind::Error => self.error_container,
        }
    }

    /// Читаемый цвет текста/иконки поверх статусного контейнера.
    pub fn on_status_container(&self, kind: StatusKind) -> Color32 {
        let bg = self.status_container(kind);
        let preferred = match kind {
            StatusKind::Ok => mix(
                self.ok,
                self.on_surface,
                if self.dark { 0.35 } else { 0.55 },
            ),
            StatusKind::Warn => mix(
                self.warn,
                self.on_surface,
                if self.dark { 0.35 } else { 0.60 },
            ),
            StatusKind::Error => mix(
                self.error,
                self.on_surface,
                if self.dark { 0.35 } else { 0.55 },
            ),
        };
        if contrast_ratio(preferred, bg) >= 4.5 {
            preferred
        } else {
            self.on_color(bg)
        }
    }

    /// Базовый семантический цвет для расширенных бейджей (build/run/info/neutral и т.д.).
    pub fn badge_color(&self, kind: BadgeKind) -> Color32 {
        match kind {
            BadgeKind::Ok => self.ok,
            BadgeKind::Warn => self.warn,
            BadgeKind::Error => self.error,
            BadgeKind::Info => self.info,
            BadgeKind::Running => self.running,
            BadgeKind::Neutral => self.neutral,
        }
    }

    /// Контейнерная заливка для расширенных бейджей.
    pub fn badge_container(&self, kind: BadgeKind) -> Color32 {
        match kind {
            BadgeKind::Ok => self.ok_container,
            BadgeKind::Warn => self.warn_container,
            BadgeKind::Error => self.error_container,
            BadgeKind::Info => self.info_container,
            BadgeKind::Running => self.running_container,
            BadgeKind::Neutral => self.neutral_container,
        }
    }

    /// Контентный цвет для сплошного бейджа (на badge_color).
    pub fn on_badge(&self, kind: BadgeKind) -> Color32 {
        match kind {
            BadgeKind::Ok => self.on_ok,
            BadgeKind::Warn => self.on_warn,
            BadgeKind::Error => self.on_error,
            BadgeKind::Info => self.on_info,
            BadgeKind::Running => self.on_running,
            BadgeKind::Neutral => self.on_neutral,
        }
    }

    /// Читаемый цвет текста/иконки поверх контейнерного бейджа.
    pub fn on_badge_container(&self, kind: BadgeKind) -> Color32 {
        let bg = self.badge_container(kind);
        let base = self.badge_color(kind);
        let preferred = mix(base, self.on_surface, if self.dark { 0.35 } else { 0.55 });
        if contrast_ratio(preferred, bg) >= 4.5 {
            preferred
        } else {
            self.on_color(bg)
        }
    }

    /// Маппинг статуса сборки в существующий BadgeKind (без дублирования палитры).
    pub fn build_status_badge_kind(kind: BuildStatusKind) -> BadgeKind {
        match kind {
            BuildStatusKind::Idle => BadgeKind::Neutral,
            BuildStatusKind::Running => BadgeKind::Running,
            BuildStatusKind::Success => BadgeKind::Ok,
            BuildStatusKind::Failed => BadgeKind::Error,
            BuildStatusKind::Cancelled => BadgeKind::Warn,
        }
    }

    /// Цвет текста/индикатора статуса сборки для вывода на нейтральных поверхностях.
    pub fn build_status_color(&self, kind: BuildStatusKind) -> Color32 {
        match kind {
            BuildStatusKind::Idle => self.on_surface_variant,
            BuildStatusKind::Running => self.running,
            BuildStatusKind::Success => self.ok,
            BuildStatusKind::Failed => self.error,
            BuildStatusKind::Cancelled => self.warn,
        }
    }

    /// Контейнер статуса сборки (для бейджа/плашки в UI).
    pub fn build_status_container(&self, kind: BuildStatusKind) -> Color32 {
        self.badge_container(Self::build_status_badge_kind(kind))
    }

    /// Контрастный foreground для контейнера статуса сборки.
    pub fn build_status_on_container(&self, kind: BuildStatusKind) -> Color32 {
        self.on_badge_container(Self::build_status_badge_kind(kind))
    }

    /// Цвет focus-ring с достаточной видимостью на слоистых поверхностях.
    pub fn focus_ring(&self) -> Color32 {
        self.focus_ring_cache
    }

    /// Более тонкий focus-ring для плотных контролов.
    pub fn focus_ring_subtle(&self) -> Color32 {
        self.focus_ring_subtle_cache
    }

    /// Усиленный focus-ring для high-emphasis/keyboard-only контекста.
    pub fn focus_ring_strong(&self) -> Color32 {
        self.focus_ring_strong_cache
    }

    /// Удобство: hover-оверлей поверх базовой заливки.
    pub fn hovered(&self, base: Color32) -> Color32 {
        apply_state(base, self.state_hover)
    }

    /// Удобство: pressed-оверлей поверх базовой заливки.
    pub fn pressed(&self, base: Color32) -> Color32 {
        apply_state(base, self.state_pressed)
    }

    /// Удобство: selected-оверлей поверх базовой заливки.
    pub fn selected(&self, base: Color32) -> Color32 {
        apply_state(base, self.state_selected)
    }

    /// Цвет disabled-текста, остающийся различимым на заданном фоне.
    pub fn disabled_text_on(&self, bg: Color32) -> Color32 {
        let candidate = composite_over(self.disabled_content, bg);
        // Ensure at least a modest contrast so it doesn't disappear on glass.
        if contrast_ratio(candidate, bg) >= 2.8 {
            return self.disabled_content;
        }
        with_alpha(self.on_surface, if self.dark { 185 } else { 175 })
    }

    /// Disabled-заливка для контролов на поверхности.
    pub fn disabled_fill(&self, base: Color32) -> Color32 {
        apply_state(base, self.disabled_container)
    }

    /// Многослойная стеклянная заливка для конкретной роли.
    pub fn glass_fill(&self, kind: GlassKind) -> Color32 {
        match kind {
            GlassKind::Sidebar => self.glass_fill_sidebar_cache,
            GlassKind::Panel => self.glass_fill_panel_cache,
            GlassKind::Popover => self.glass_fill_popover_cache,
            GlassKind::Modal => self.glass_fill_modal_cache,
        }
    }

    /// Градиент стеклянной поверхности (верх/низ) + edge-блик.
    pub fn glass_gradient(&self, kind: GlassKind) -> GlassGradient {
        match kind {
            GlassKind::Sidebar => self.glass_gradient_sidebar_cache,
            GlassKind::Panel => self.glass_gradient_panel_cache,
            GlassKind::Popover => self.glass_gradient_popover_cache,
            GlassKind::Modal => self.glass_gradient_modal_cache,
        }
    }

    /// Акцентный градиент для primary/selected поверхностей.
    pub fn accent_gradient(&self) -> AccentGradient {
        self.accent_gradient_cache
    }

    /// Более мягкий акцентный градиент для вторичных/тонированных поверхностей.
    pub fn accent_gradient_subtle(&self) -> AccentGradient {
        self.accent_gradient_subtle_cache
    }

    /// Параметры внешней тени для типа поверхности.
    pub fn shadow_spec(&self, kind: ShadowKind) -> ShadowSpec {
        match kind {
            ShadowKind::Panel => self.shadow_panel_cache,
            ShadowKind::Popover => self.shadow_popover_cache,
            ShadowKind::Modal => self.shadow_modal_cache,
        }
    }

    /// Внутреннее свечение для активных/выбранных интерактивных элементов.
    pub fn inner_glow(&self, emphasized: bool) -> Color32 {
        if emphasized {
            self.inner_glow_emphasized_cache
        } else {
            self.inner_glow_cache
        }
    }

    /// Цвет границы для интерактивных состояний.
    pub fn interactive_stroke(&self, state: InteractiveState) -> Color32 {
        match state {
            InteractiveState::Rest => self.stroke_rest_cache,
            InteractiveState::Hover => self.stroke_hover_cache,
            InteractiveState::Active => self.stroke_active_cache,
            InteractiveState::Focused => self.focus_ring_cache,
            InteractiveState::Disabled => self.stroke_disabled_cache,
        }
    }
}

/// Уровень поверхности для консистентной слоистости UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum SurfaceLevel {
    /// Фон приложения.
    App,
    /// Базовая поверхность.
    Base,
    /// Углублённая поверхность.
    Sunken,
    /// Низкий контейнер.
    ContainerLow,
    /// Стандартный контейнер.
    Container,
    /// Высокий контейнер.
    ContainerHigh,
    /// Самый высокий контейнер.
    ContainerHighest,
    /// Оверлей/стеклянный слой.
    Overlay,
}

/// Тип state-оверлея для интерактивных состояний.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum StateKind {
    /// Наведение.
    Hover,
    /// Нажатие.
    Pressed,
    /// Фокус.
    Focus,
    /// Перетаскивание.
    Dragged,
    /// Выбор.
    Selected,
    /// Отключённое состояние.
    Disabled,
}

/// Роль стеклянной поверхности.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum GlassKind {
    /// Боковая панель.
    Sidebar,
    /// Обычная панель.
    Panel,
    /// Поповер/всплывающий слой.
    Popover,
    /// Модальное окно.
    Modal,
}

/// Семантический статус.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum StatusKind {
    /// Успех.
    Ok,
    /// Предупреждение.
    Warn,
    /// Ошибка.
    Error,
}

/// Расширенный семантический статус для бейджей/индикаторов (build/run/info/neutral).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum BadgeKind {
    /// Успех.
    Ok,
    /// Предупреждение.
    Warn,
    /// Ошибка.
    Error,
    /// Информационный статус.
    Info,
    /// Выполняется / запущено (build/run).
    Running,
    /// Нейтральный/вторичный бейдж.
    Neutral,
}

/// Семантический статус сборки/запуска (для UI вывода сборки и статусов).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum BuildStatusKind {
    /// Нет активной сборки / ожидание.
    Idle,
    /// Сборка/запуск выполняется.
    Running,
    /// Сборка завершена успешно.
    Success,
    /// Сборка завершена с ошибкой.
    Failed,
    /// Сборка остановлена/отменена.
    Cancelled,
}

/// Тип поверхности для выбора тени.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ShadowKind {
    /// Тень панели.
    Panel,
    /// Тень поповера.
    Popover,
    /// Тень модального окна.
    Modal,
}

/// Интерактивное состояние элемента.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum InteractiveState {
    /// Обычное состояние.
    Rest,
    /// Наведение.
    Hover,
    /// Активное/нажатое состояние.
    Active,
    /// Фокус.
    Focused,
    /// Отключено.
    Disabled,
}

/// Готовый набор параметров стеклянного стиля.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub struct GlassStyle {
    /// Заливка.
    pub fill: Color32,
    /// Обводка.
    pub stroke: Color32,
    /// Блик.
    pub highlight: Color32,
    /// Тень.
    pub shadow: Color32,
    /// Радиус скругления.
    pub radius: u8,
}

/// Градиент стеклянной поверхности (верх/низ) + edge-блик.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub struct GlassGradient {
    /// Верхняя точка градиента.
    pub top: Color32,
    /// Нижняя точка градиента.
    pub bottom: Color32,
    /// Цвет кромки/блика.
    pub edge: Color32,
}

/// Акцентный градиент для primary-действий.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub struct AccentGradient {
    /// Верхняя точка градиента.
    pub top: Color32,
    /// Нижняя точка градиента.
    pub bottom: Color32,
    /// Блик (sheen).
    pub sheen: Color32,
    /// Цвет границы.
    pub border: Color32,
}

/// Рецепт тени (для egui Shadow / ручной отрисовки).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub struct ShadowSpec {
    /// Цвет тени.
    pub color: Color32,
    /// Размытие.
    pub blur: u8,
    /// Расширение.
    pub spread: u8,
    /// Смещение по Y.
    pub offset_y: i8,
}

/// UI design tokens (spacing, radius, typography, elevation, motion).
/// Константы, чтобы UI-код использовал единый ритм.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct UiTokens;

#[allow(dead_code)]
impl UiTokens {
    /// Базовая сетка 8pt.
    pub const GRID: f32 = 8.0;
    /// Полушаг сетки (4pt).
    pub const GRID_HALF: f32 = 4.0;

    /// 8pt-алиасы отступов (дополнительно к SPACING, старые значения сохранены).
    pub const SPACE_2: f32 = 2.0;
    pub const SPACE_4: f32 = 4.0;
    pub const SPACE_8: f32 = 8.0;
    pub const SPACE_12: f32 = 12.0;
    pub const SPACE_16: f32 = 16.0;
    pub const SPACE_24: f32 = 24.0;
    pub const SPACE_32: f32 = 32.0;

    /// 8pt-friendly алиасы радиусов (дополнительно к RADIUS, старые значения сохранены).
    pub const RADIUS_4: u8 = 4;
    pub const RADIUS_8: u8 = 8;
    pub const RADIUS_12: u8 = 12;
    pub const RADIUS_16: u8 = 16;
    pub const RADIUS_20: u8 = 20;
    pub const RADIUS_24: u8 = 24;
    pub const RADIUS_PILL: u8 = 255;

    /// Шкала отступов.
    pub const SPACING: SpacingTokens = SpacingTokens {
        xxs: 2.0,
        xs: 4.0,
        sm: 8.0,
        md: 12.0,
        lg: 16.0,
        xl: 24.0,
        xxl: 32.0,
    };

    /// Шкала радиусов.
    pub const RADIUS: RadiusTokens = RadiusTokens {
        xs: 6,
        sm: 10,
        md: 12,
        lg: 16,
        xl: 20,
        pill: 255,
    };

    /// Базовая типографическая шкала (размеры).
    pub const TYPE: TypographyTokens = TypographyTokens {
        micro: 11.0,
        caption: 12.0,
        body_sm: 13.0,
        body: 14.0,
        title_sm: 16.0,
        title: 20.0,
        headline: 24.0,
        code: 13.0,
    };

    /// Role-based type scale with line heights (px). `tabular` marks numeric/data roles
    /// that should prefer tabular figures where the font/runtime supports it.
    pub const TYPE_ROLE: TypographyRoleTokens = TypographyRoleTokens {
        micro: TypeRoleSpec {
            size: 11.0,
            line_height: 14.0,
            tabular: false,
        },
        caption: TypeRoleSpec {
            size: 12.0,
            line_height: 16.0,
            tabular: false,
        },
        body: TypeRoleSpec {
            size: 14.0,
            line_height: 20.0,
            tabular: false,
        },
        body_sm: TypeRoleSpec {
            size: 13.0,
            line_height: 18.0,
            tabular: false,
        },
        title_sm: TypeRoleSpec {
            size: 16.0,
            line_height: 22.0,
            tabular: false,
        },
        title: TypeRoleSpec {
            size: 20.0,
            line_height: 28.0,
            tabular: false,
        },
        headline: TypeRoleSpec {
            size: 24.0,
            line_height: 32.0,
            tabular: false,
        },
        code: TypeRoleSpec {
            size: 13.0,
            line_height: 18.0,
            tabular: false,
        },
        code_sm: TypeRoleSpec {
            size: 12.0,
            line_height: 16.0,
            tabular: false,
        },
        metric: TypeRoleSpec {
            size: 20.0,
            line_height: 24.0,
            tabular: true,
        },
        line_number: TypeRoleSpec {
            size: 12.0,
            line_height: 16.0,
            tabular: true,
        },
    };

    /// Доп. роль: подпись/лейбл.
    pub const TYPE_LABEL: TypeRoleSpec = TypeRoleSpec {
        size: 12.0,
        line_height: 16.0,
        tabular: false,
    };
    /// Доп. роль: кнопка.
    pub const TYPE_BUTTON: TypeRoleSpec = TypeRoleSpec {
        size: 13.0,
        line_height: 16.0,
        tabular: false,
    };
    /// Доп. роль: overline.
    pub const TYPE_OVERLINE: TypeRoleSpec = TypeRoleSpec {
        size: 11.0,
        line_height: 14.0,
        tabular: false,
    };
    /// Доп. роль: статус/счётчик.
    pub const TYPE_STATUS: TypeRoleSpec = TypeRoleSpec {
        size: 12.0,
        line_height: 16.0,
        tabular: true,
    };

    /// Шкала elevation (условные уровни).
    pub const ELEVATION: ElevationTokens = ElevationTokens {
        level0: 0.0,
        level1: 1.0,
        level2: 2.0,
        level3: 4.0,
        level4: 8.0,
    };

    /// Длительности анимаций (мс).
    pub const MOTION_MS: MotionTokens = MotionTokens {
        fast: 90,
        base: 140,
        slow: 220,
    };
}

/// Токены отступов.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct SpacingTokens {
    /// Очень маленький отступ.
    pub xxs: f32,
    /// Минимальный отступ.
    pub xs: f32,
    /// Малый отступ.
    pub sm: f32,
    /// Средний отступ.
    pub md: f32,
    /// Большой отступ.
    pub lg: f32,
    /// Очень большой отступ.
    pub xl: f32,
    /// Максимальный отступ.
    pub xxl: f32,
}

/// Токены радиусов скругления.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct RadiusTokens {
    /// Очень малый радиус.
    pub xs: u8,
    /// Малый радиус.
    pub sm: u8,
    /// Средний радиус.
    pub md: u8,
    /// Большой радиус.
    pub lg: u8,
    /// Очень большой радиус.
    pub xl: u8,
    /// Полностью скруглённый (pill).
    pub pill: u8,
}

/// Базовые типографические размеры.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct TypographyTokens {
    /// Микро-текст.
    pub micro: f32,
    /// Подпись.
    pub caption: f32,
    /// Компактный body.
    pub body_sm: f32,
    /// Основной body.
    pub body: f32,
    /// Малый заголовок.
    pub title_sm: f32,
    /// Заголовок.
    pub title: f32,
    /// Крупный заголовок.
    pub headline: f32,
    /// Код/моноширинный текст.
    pub code: f32,
}

/// Описание типографической роли (размер, line-height, табличные цифры).
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct TypeRoleSpec {
    /// Размер шрифта (px).
    pub size: f32,
    /// Рекомендуемая высота строки (px).
    pub line_height: f32,
    /// Предпочитать табличные цифры для выравнивания чисел.
    pub tabular: bool,
}

/// Role-based типографические токены.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct TypographyRoleTokens {
    /// Микро-роль.
    pub micro: TypeRoleSpec,
    /// Подпись.
    pub caption: TypeRoleSpec,
    /// Основной текст.
    pub body: TypeRoleSpec,
    /// Компактный текст.
    pub body_sm: TypeRoleSpec,
    /// Малый заголовок.
    pub title_sm: TypeRoleSpec,
    /// Заголовок.
    pub title: TypeRoleSpec,
    /// Крупный заголовок.
    pub headline: TypeRoleSpec,
    /// Код.
    pub code: TypeRoleSpec,
    /// Компактный код.
    pub code_sm: TypeRoleSpec,
    /// Метрики/числа.
    pub metric: TypeRoleSpec,
    /// Номера строк.
    pub line_number: TypeRoleSpec,
}

/// Токены elevation.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct ElevationTokens {
    /// Уровень 0.
    pub level0: f32,
    /// Уровень 1.
    pub level1: f32,
    /// Уровень 2.
    pub level2: f32,
    /// Уровень 3.
    pub level3: f32,
    /// Уровень 4.
    pub level4: f32,
}

/// Токены длительностей анимаций.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct MotionTokens {
    /// Быстрая анимация (мс).
    pub fast: u16,
    /// Базовая анимация (мс).
    pub base: u16,
    /// Медленная анимация (мс).
    pub slow: u16,
}

// ---------------------------
// Color helpers
// ---------------------------

/// Установить альфу цвета, сохранив RGB.
#[allow(dead_code)]
#[inline]
pub fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

#[inline]
fn clamp_u8(v: f32) -> u8 {
    if !v.is_finite() {
        return 0;
    }
    v.round().clamp(0.0, 255.0) as u8
}

#[inline]
fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    // f32-lerp + явный clamp: безопасно от NaN/выхода за диапазон.
    let af = a as f32;
    let bf = b as f32;
    clamp_u8(af + (bf - af) * t)
}

/// Линейная смесь двух цветов (включая альфу), t в [0, 1].
#[allow(dead_code)]
#[inline]
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    // NaN -> безопасный fallback 0.0; +/-inf clamp-ятся к границам.
    let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
    // r/g/b/a() возвращают premultiplied-байты; смешиваем в том же пространстве.
    Color32::from_rgba_premultiplied(
        lerp_u8(a.r(), b.r(), t),
        lerp_u8(a.g(), b.g(), t),
        lerp_u8(a.b(), b.b(), t),
        lerp_u8(a.a(), b.a(), t),
    )
}

/// Осветлить цвет в HSL-пространстве на `amount` (может быть отрицательным).
#[allow(dead_code)]
#[inline]
pub fn lighten(color: Color32, amount: f32) -> Color32 {
    let amount = if amount.is_finite() {
        amount.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let (h, s, l) = rgb_to_hsl(color);
    let l = (l + amount).clamp(0.0, 1.0);
    with_alpha(hsl_to_rgb(h, s, l), color.a())
}

/// Затемнить цвет в HSL-пространстве на `amount`.
#[allow(dead_code)]
#[inline]
pub fn darken(color: Color32, amount: f32) -> Color32 {
    lighten(color, -amount)
}

/// Относительная яркость (sRGB) для расчёта контраста.
#[allow(dead_code)]
pub fn luminance(color: Color32) -> f32 {
    fn channel(v: u8) -> f32 {
        let x = v as f32 / 255.0;
        if x <= 0.03928 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

/// Контраст WCAG между двумя цветами (альфа игнорируется, как непрозрачные).
#[allow(dead_code)]
pub fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    let la = luminance(a);
    let lb = luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Выбрать светлый или тёмный foreground по реальному контрасту.
#[allow(dead_code)]
pub fn contrasting_on(bg: Color32, light: Color32, dark: Color32) -> Color32 {
    let light_cr = contrast_ratio(bg, light);
    let dark_cr = contrast_ratio(bg, dark);
    if dark_cr >= light_cr {
        dark
    } else {
        light
    }
}

/// Гарантировать минимальный контраст foreground к фону.
#[allow(dead_code)]
pub fn ensure_contrast(
    preferred: Color32,
    bg: Color32,
    min_ratio: f32,
    light_fallback: Color32,
    dark_fallback: Color32,
) -> Color32 {
    if contrast_ratio(preferred, bg) >= min_ratio {
        return preferred;
    }
    contrasting_on(bg, light_fallback, dark_fallback)
}

/// Альфа-композитинг foreground поверх непрозрачного background.
#[allow(dead_code)]
#[inline]
pub fn composite_over(fg: Color32, bg: Color32) -> Color32 {
    let a = (fg.a() as f32 / 255.0).clamp(0.0, 1.0);
    let inv = 1.0 - a;
    // fg каналы premultiplied; bg непрозрачный (a=255). Результат — непрозрачный premultiplied.
    Color32::from_rgba_premultiplied(
        clamp_u8(fg.r() as f32 + bg.r() as f32 * inv),
        clamp_u8(fg.g() as f32 + bg.g() as f32 * inv),
        clamp_u8(fg.b() as f32 + bg.b() as f32 * inv),
        255,
    )
}

/// Наложить state-overlay поверх базового цвета.
#[allow(dead_code)]
#[inline]
pub fn apply_state(base: Color32, overlay: Color32) -> Color32 {
    // Alpha blend overlay over base (both premultiplied).
    let oa = (overlay.a() as f32 / 255.0).clamp(0.0, 1.0);
    let inv = 1.0 - oa;
    let out_a = clamp_u8(overlay.a() as f32 + base.a() as f32 * inv);
    Color32::from_rgba_premultiplied(
        clamp_u8(overlay.r() as f32 + base.r() as f32 * inv),
        clamp_u8(overlay.g() as f32 + base.g() as f32 * inv),
        clamp_u8(overlay.b() as f32 + base.b() as f32 * inv),
        out_a,
    )
}

fn rgb_to_hsl(c: Color32) -> (f32, f32, f32) {
    let r = c.r() as f32 / 255.0;
    let g = c.g() as f32 / 255.0;
    let b = c.b() as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if (max - min).abs() < f32::EPSILON {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if (max - r).abs() < f32::EPSILON {
        ((g - b) / d + if g < b { 6.0 } else { 0.0 }) * 60.0
    } else if (max - g).abs() < f32::EPSILON {
        ((b - r) / d + 2.0) * 60.0
    } else {
        ((r - g) / d + 4.0) * 60.0
    };
    (h, s, l)
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> Color32 {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = (h.rem_euclid(360.0)) / 60.0;
    let x = c * (1.0 - ((hp % 2.0) - 1.0).abs());
    let (r1, g1, b1) = match hp as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    Color32::from_rgb(
        clamp_u8((r1 + m) * 255.0),
        clamp_u8((g1 + m) * 255.0),
        clamp_u8((b1 + m) * 255.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_aa_text(fg: Color32, bg: Color32, ctx: &str) {
        let cr = contrast_ratio(fg, bg);
        assert!(
            cr >= 4.5,
            "{ctx}: contrast ratio {cr:.2} < 4.5 (fg={:?}, bg={:?})",
            fg,
            bg
        );
    }

    fn assert_non_text_min(fg: Color32, bg: Color32, min: f32, ctx: &str) {
        let cr = contrast_ratio(fg, bg);
        assert!(
            cr >= min,
            "{ctx}: contrast ratio {cr:.2} < {min:.2} (fg={:?}, bg={:?})",
            fg,
            bg
        );
    }

    #[test]
    fn from_seed_is_deterministic() {
        let a = MaterialTheme::from_seed([122, 162, 247], true);
        let b = MaterialTheme::from_seed([122, 162, 247], true);
        assert_eq!(a.primary, b.primary);
        assert_eq!(a.on_surface, b.on_surface);
        assert_eq!(a.glass_panel, b.glass_panel);
        assert_eq!(a.focus_ring(), b.focus_ring());
        assert_eq!(
            a.glass_fill(GlassKind::Modal),
            b.glass_fill(GlassKind::Modal)
        );

        let c = MaterialTheme::coreide_default(false);
        let d = MaterialTheme::coreide_default(false);
        assert_eq!(c.background, d.background);
        assert_eq!(c.accent_gradient().top, d.accent_gradient().top);
    }

    #[test]
    fn with_alpha_and_mix_invariants() {
        // Use premultiplied values to keep expectations stable (Color32 stores premultiplied).
        let a = Color32::from_rgba_premultiplied(10, 20, 30, 40);
        let b = Color32::from_rgba_premultiplied(200, 100, 0, 255);

        // with_alpha sets alpha (opaque case preserves RGB)
        let c = with_alpha(Color32::from_rgb(10, 20, 30), 255);
        assert_eq!((c.r(), c.g(), c.b(), c.a()), (10, 20, 30, 255));
        let c2 = with_alpha(Color32::from_rgb(10, 20, 30), 0);
        assert_eq!(c2.a(), 0);

        // mix boundaries and clamp
        assert_eq!(mix(a, b, 0.0), a);
        assert_eq!(mix(a, b, 1.0), b);
        assert_eq!(mix(a, b, -10.0), a);
        assert_eq!(mix(a, b, 10.0), b);
        let mid = mix(a, b, 0.5);
        assert!(mid.r() > a.r() && mid.r() < b.r());
        assert!(mid.a() > a.a() && mid.a() < b.a());

        // non-finite t must not panic and must be deterministic (saturating/clamped)
        let nan1 = mix(a, b, f32::NAN);
        let nan2 = mix(a, b, f32::NAN);
        assert_eq!(nan1, nan2);
        assert_eq!(mix(a, b, f32::INFINITY), b);
        assert_eq!(mix(a, b, f32::NEG_INFINITY), a);
    }

    #[test]
    fn composite_and_state_are_safe() {
        let base = Color32::from_rgb(100, 110, 120);
        let overlay = Color32::from_rgba_unmultiplied(255, 0, 0, 128);
        let blended = apply_state(base, overlay);
        assert!(blended.r() > base.r());
        assert!(blended.g() < base.g());

        let over = composite_over(overlay, base);
        assert_eq!(over, blended);

        // extremes / no panic
        let _ = composite_over(Color32::from_rgba_unmultiplied(0, 0, 0, 0), base);
        let _ = composite_over(Color32::from_rgba_unmultiplied(255, 255, 255, 255), base);
    }

    #[test]
    fn glass_tokens_are_opaque_enough_and_layered() {
        for dark in [true, false] {
            let t = MaterialTheme::coreide_default(dark);
            // Достаточная непрозрачность для "стекла" (не исчезает на фоне окна).
            assert!(t.glass.a() >= 170, "glass too transparent ({dark})");
            assert!(
                t.glass_panel.a() >= t.glass.a(),
                "panel should be >= glass ({dark})"
            );
            assert!(
                t.glass_card.a() >= t.glass.a(),
                "card should be >= glass ({dark})"
            );
            assert!(
                t.glass_modal.a() >= t.glass_panel.a(),
                "modal should be >= panel ({dark})"
            );
            assert!(t.glass_modal.a() >= 230, "modal should be dense ({dark})");

            // Glass fills (actual window/panel fills) are also opaque enough.
            for kind in [
                GlassKind::Sidebar,
                GlassKind::Panel,
                GlassKind::Popover,
                GlassKind::Modal,
            ] {
                let fill = t.glass_fill(kind);
                assert!(
                    fill.a() >= 170,
                    "glass_fill {:?} too transparent ({dark})",
                    kind
                );
                let bg = t.effective_glass_bg(kind);
                // Effective bg must be fully opaque after compositing over opaque surface.
                assert_eq!(bg.a(), 255);
            }
        }
    }

    #[test]
    fn wcag_aa_main_text_pairs_dark_and_light() {
        for dark in [true, false] {
            let t = MaterialTheme::coreide_default(dark);
            let mode = if dark { "dark" } else { "light" };

            // Main text on core surfaces
            assert_aa_text(
                t.on_surface,
                t.background,
                &format!("{mode} on_surface/background"),
            );
            assert_aa_text(
                t.on_surface,
                t.surface,
                &format!("{mode} on_surface/surface"),
            );
            assert_aa_text(
                t.on_surface,
                t.surface_container,
                &format!("{mode} on_surface/surface_container"),
            );
            assert_aa_text(
                t.on_surface,
                t.surface_container_high,
                &format!("{mode} on_surface/surface_container_high"),
            );
            assert_aa_text(
                t.on_surface_variant,
                t.surface,
                &format!("{mode} on_surface_variant/surface"),
            );
            assert_aa_text(
                t.on_surface_variant,
                t.surface_container,
                &format!("{mode} on_surface_variant/surface_container"),
            );

            // Primary/content pairs
            assert_aa_text(
                t.on_primary,
                t.primary,
                &format!("{mode} on_primary/primary"),
            );
            assert_aa_text(
                t.on_primary_container,
                t.primary_container,
                &format!("{mode} on_primary_container/primary_container"),
            );
            assert_aa_text(
                t.on_secondary_container,
                t.secondary_container,
                &format!("{mode} on_secondary_container/secondary_container"),
            );
            assert_aa_text(
                t.on_tertiary_container,
                t.tertiary_container,
                &format!("{mode} on_tertiary_container/tertiary_container"),
            );

            // Status pairs
            assert_aa_text(t.on_ok, t.ok, &format!("{mode} on_ok/ok"));
            assert_aa_text(t.on_warn, t.warn, &format!("{mode} on_warn/warn"));
            assert_aa_text(t.on_error, t.error, &format!("{mode} on_error/error"));
            assert_aa_text(
                t.on_status_container(StatusKind::Ok),
                t.status_container(StatusKind::Ok),
                &format!("{mode} on_ok_container"),
            );
            assert_aa_text(
                t.on_status_container(StatusKind::Warn),
                t.status_container(StatusKind::Warn),
                &format!("{mode} on_warn_container"),
            );
            assert_aa_text(
                t.on_status_container(StatusKind::Error),
                t.status_container(StatusKind::Error),
                &format!("{mode} on_error_container"),
            );

            // Glass text readability (primary text should be AA on effective glass bg)
            for kind in [
                GlassKind::Sidebar,
                GlassKind::Panel,
                GlassKind::Popover,
                GlassKind::Modal,
            ] {
                let bg = t.effective_glass_bg(kind);
                let fg = t.on_glass(kind);
                let fg2 = t.on_glass_variant(kind);
                assert_aa_text(fg, bg, &format!("{mode} on_glass({kind:?})"));
                assert!(
                    contrast_ratio(fg2, bg) >= 3.8,
                    "{mode} on_glass_variant({kind:?}) too low: {}",
                    contrast_ratio(fg2, bg)
                );
            }
        }
    }

    #[test]
    fn focus_ring_has_min_non_text_contrast() {
        for dark in [true, false] {
            let t = MaterialTheme::coreide_default(dark);
            let mode = if dark { "dark" } else { "light" };
            // Focus indicator should be visible against common surfaces (WCAG non-text >= 3:1 target).
            let ring = t.focus_ring();
            for (name, bg) in [
                ("surface", t.surface),
                ("surface_container", t.surface_container),
                (
                    "glass_panel",
                    composite_over(t.glass_panel, t.surface_container),
                ),
            ] {
                assert_non_text_min(ring, bg, 2.8, &format!("{mode} focus_ring/{name}"));
            }
            // Strong ring should also remain visible as a non-text indicator.
            assert_non_text_min(
                t.focus_ring_strong(),
                t.surface,
                2.8,
                &format!("{mode} focus_ring_strong/surface"),
            );
        }
    }

    #[test]
    fn cached_accessors_match_expected_values() {
        let t = MaterialTheme::coreide_default(true);
        // spot-check a few cached accessors are stable/consistent
        assert_eq!(t.glass_fill(GlassKind::Panel), t.glass_panel);
        assert_eq!(t.glass_fill(GlassKind::Modal), t.glass_modal);
        let g = t.glass_gradient(GlassKind::Panel);
        assert_eq!(g, t.glass_gradient(GlassKind::Panel));
        let s = t.shadow_spec(ShadowKind::Popover);
        assert_eq!(s.blur, 28);
        assert_eq!(
            t.interactive_stroke(InteractiveState::Focused),
            t.focus_ring()
        );
        assert_eq!(t.inner_glow(false), t.glass_inner_glow);
    }

    #[test]
    fn light_theme_contrast_and_glass_readability() {
        let t = MaterialTheme::coreide_default(false);

        // Core surfaces in light theme must keep text readable.
        assert_aa_text(t.on_surface, t.background, "light on_surface/background");
        assert_aa_text(t.on_surface, t.surface, "light on_surface/surface");
        assert_aa_text(
            t.on_surface_variant,
            t.surface_container,
            "light on_surface_variant/surface_container",
        );
        assert_aa_text(
            t.primary,
            t.surface,
            "light primary/surface (accent readable)",
        );
        assert_aa_text(t.on_primary, t.primary, "light on_primary/primary");

        // Glass should not wash out text (effective opaque bg used for checks).
        for kind in [
            GlassKind::Sidebar,
            GlassKind::Panel,
            GlassKind::Popover,
            GlassKind::Modal,
        ] {
            let bg = t.effective_glass_bg(kind);
            assert_aa_text(t.on_glass(kind), bg, &format!("light on_glass({kind:?})"));
            let variant = t.on_glass_variant(kind);
            assert!(
                contrast_ratio(variant, bg) >= 3.8,
                "light on_glass_variant({kind:?}) too low: {:.2}",
                contrast_ratio(variant, bg)
            );
        }

        // Light glass should remain translucent/tinted (not fully opaque "milky" fill).
        assert!(
            t.glass_fill(GlassKind::Panel).a() < 245,
            "light panel glass should not be near-opaque"
        );
        assert!(
            t.glass_fill(GlassKind::Sidebar).a() < 235,
            "light sidebar glass should keep some translucency"
        );
    }

    #[test]
    fn semantic_badge_tokens_have_readable_contrast() {
        for dark in [true, false] {
            let t = MaterialTheme::coreide_default(dark);
            let mode = if dark { "dark" } else { "light" };
            for kind in [
                BadgeKind::Ok,
                BadgeKind::Warn,
                BadgeKind::Error,
                BadgeKind::Info,
                BadgeKind::Running,
                BadgeKind::Neutral,
            ] {
                let solid = t.badge_color(kind);
                let on_solid = t.on_badge(kind);
                assert_aa_text(on_solid, solid, &format!("{mode} on_badge({kind:?})/badge"));

                let container = t.badge_container(kind);
                let on_container = t.on_badge_container(kind);
                assert_aa_text(
                    on_container,
                    container,
                    &format!("{mode} on_badge_container({kind:?})/badge_container"),
                );
            }
        }
    }

    #[test]
    fn running_badge_and_build_status_contrast() {
        for dark in [true, false] {
            let t = MaterialTheme::coreide_default(dark);
            let mode = if dark { "dark" } else { "light" };

            // Explicit running badge contrast (build/run status indicator).
            assert_aa_text(
                t.on_badge(BadgeKind::Running),
                t.badge_color(BadgeKind::Running),
                &format!("{mode} running badge solid"),
            );
            assert_aa_text(
                t.on_badge_container(BadgeKind::Running),
                t.badge_container(BadgeKind::Running),
                &format!("{mode} running badge container"),
            );

            // Build status helpers map to existing badge/status palette.
            assert_eq!(
                MaterialTheme::build_status_badge_kind(BuildStatusKind::Idle),
                BadgeKind::Neutral
            );
            assert_eq!(
                MaterialTheme::build_status_badge_kind(BuildStatusKind::Running),
                BadgeKind::Running
            );
            assert_eq!(
                MaterialTheme::build_status_badge_kind(BuildStatusKind::Success),
                BadgeKind::Ok
            );
            assert_eq!(
                MaterialTheme::build_status_badge_kind(BuildStatusKind::Failed),
                BadgeKind::Error
            );
            assert_eq!(
                MaterialTheme::build_status_badge_kind(BuildStatusKind::Cancelled),
                BadgeKind::Warn
            );

            // Build output/status text colors must stay readable on common output surfaces.
            let output_bgs = [
                ("surface", t.surface),
                ("surface_container", t.surface_container),
                ("surface_container_low", t.surface_container_low),
                ("surface_container_high", t.surface_container_high),
                (
                    "glass_panel_effective",
                    t.effective_glass_bg(GlassKind::Panel),
                ),
            ];
            for (name, bg) in output_bgs {
                assert_aa_text(
                    t.build_status_color(BuildStatusKind::Success),
                    bg,
                    &format!("{mode} build success text/{name}"),
                );
                assert_aa_text(
                    t.build_status_color(BuildStatusKind::Failed),
                    bg,
                    &format!("{mode} build failed text/{name}"),
                );
                assert_aa_text(
                    t.build_status_color(BuildStatusKind::Running),
                    bg,
                    &format!("{mode} build running text/{name}"),
                );
                assert_aa_text(
                    t.build_status_color(BuildStatusKind::Cancelled),
                    bg,
                    &format!("{mode} build cancelled text/{name}"),
                );
                // Idle uses secondary text tone.
                assert!(
                    contrast_ratio(t.build_status_color(BuildStatusKind::Idle), bg) >= 4.0,
                    "{mode} build idle text/{name} too low: {:.2}",
                    contrast_ratio(t.build_status_color(BuildStatusKind::Idle), bg)
                );
            }

            // Container helpers remain AA.
            for kind in [
                BuildStatusKind::Idle,
                BuildStatusKind::Running,
                BuildStatusKind::Success,
                BuildStatusKind::Failed,
                BuildStatusKind::Cancelled,
            ] {
                let c = t.build_status_container(kind);
                let fg = t.build_status_on_container(kind);
                assert_aa_text(
                    fg,
                    c,
                    &format!("{mode} build_status_on_container({kind:?})"),
                );
            }
        }
    }

    #[test]
    fn selection_and_focus_visible_for_search_fields() {
        for dark in [true, false] {
            let t = MaterialTheme::coreide_default(dark);
            let mode = if dark { "dark" } else { "light" };
            // Search/text fields use extreme_bg/surface_container_low as background in the app.
            let field_bg = t.surface_container_low;
            let selection = composite_over(t.state_selected, field_bg);
            // Selection overlay should produce a visible delta from the field background.
            let delta = ((selection.r() as i16 - field_bg.r() as i16).abs()
                + (selection.g() as i16 - field_bg.g() as i16).abs()
                + (selection.b() as i16 - field_bg.b() as i16).abs())
                as i32;
            assert!(
                delta >= 8,
                "{mode} selection overlay too weak on search field: delta={delta}"
            );

            // Focus indicator (used as TextEdit selection stroke / focused border) stays visible.
            assert_non_text_min(
                t.focus_ring(),
                field_bg,
                2.8,
                &format!("{mode} focus_ring/search_field"),
            );
            assert_non_text_min(
                t.interactive_stroke(InteractiveState::Focused),
                field_bg,
                2.8,
                &format!("{mode} focused stroke/search_field"),
            );
        }
    }
}
