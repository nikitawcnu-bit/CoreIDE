use eframe::egui::Color32;

/// Material-inspired theme for CoreIDE.
///
/// Goals:
/// - Material You-like tonal roles derived from a seed color
/// - Liquid Glass surfaces (soft translucency, subtle highlights)
/// - Stable API for existing UI code (`MaterialTheme::from_seed`, existing fields)
/// - Extra tokens/helpers for future UI work
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct MaterialTheme {
    pub dark: bool,

    // Core roles
    pub primary: Color32,
    pub on_primary: Color32,
    pub on_primary_container: Color32,
    pub primary_container: Color32,
    pub secondary: Color32,
    pub secondary_container: Color32,
    pub on_secondary_container: Color32,
    pub tertiary: Color32,
    pub on_tertiary: Color32,
    pub tertiary_container: Color32,
    pub on_tertiary_container: Color32,

    // Surfaces / neutrals
    pub background: Color32,
    pub surface: Color32,
    pub surface_dim: Color32,
    pub surface_bright: Color32,
    pub surface_container_lowest: Color32,
    pub surface_container_low: Color32,
    pub surface_container: Color32,
    pub surface_container_high: Color32,
    pub surface_container_highest: Color32,
    pub on_surface: Color32,
    pub on_surface_variant: Color32,
    pub outline: Color32,
    pub outline_variant: Color32,

    // Inverse / overlay
    pub inverse_surface: Color32,
    pub inverse_on_surface: Color32,
    pub inverse_primary: Color32,
    pub scrim: Color32,
    pub shadow: Color32,

    // Glass / liquid surfaces
    pub glass: Color32,
    pub glass_border: Color32,
    pub glass_highlight: Color32,
    pub glass_shadow: Color32,
    pub glass_panel: Color32,
    pub glass_panel_hover: Color32,
    pub glass_panel_active: Color32,

    // Semantic status
    pub ok: Color32,
    pub on_ok: Color32,
    pub ok_container: Color32,
    pub warn: Color32,
    pub on_warn: Color32,
    pub warn_container: Color32,
    pub error: Color32,
    pub on_error: Color32,
    pub error_container: Color32,

    // State layers (for hover/focus/pressed overlays)
    pub state_hover: Color32,
    pub state_pressed: Color32,
    pub state_focus: Color32,
    pub state_dragged: Color32,
    pub disabled_container: Color32,
    pub disabled_content: Color32,
}

impl MaterialTheme {
    pub fn from_seed(seed: [u8; 3], dark: bool) -> Self {
        let seed = Color32::from_rgb(seed[0], seed[1], seed[2]);
        let (h, s, _l) = rgb_to_hsl(seed);
        let sat = (s * 0.90).clamp(0.20, 0.96);

        // Tonal anchors (Material You-ish). Tuned for IDE contrast.
        let primary = if dark { hsl_to_rgb(h, sat, 0.76) } else { hsl_to_rgb(h, sat, 0.42) };
        let on_primary = if dark {
            hsl_to_rgb(h, (sat * 0.45).clamp(0.08, 0.60), 0.12)
        } else {
            Color32::from_rgb(255, 255, 255)
        };
        let primary_container = if dark {
            hsl_to_rgb(h, (sat * 0.58).clamp(0.12, 0.75), 0.28)
        } else {
            hsl_to_rgb(h, (sat * 0.48).clamp(0.10, 0.70), 0.90)
        };
        let on_primary_container = if dark {
            hsl_to_rgb(h, (sat * 0.30).clamp(0.05, 0.60), 0.93)
        } else {
            hsl_to_rgb(h, (sat * 0.50).clamp(0.08, 0.70), 0.14)
        };

        let secondary_h = (h + 28.0) % 360.0;
        let secondary = if dark {
            hsl_to_rgb(secondary_h, 0.30, 0.76)
        } else {
            hsl_to_rgb(secondary_h, 0.32, 0.40)
        };
        let secondary_container = if dark {
            hsl_to_rgb(secondary_h, 0.24, 0.24)
        } else {
            hsl_to_rgb(secondary_h, 0.26, 0.90)
        };
        let on_secondary_container = if dark {
            hsl_to_rgb(secondary_h, 0.16, 0.93)
        } else {
            hsl_to_rgb(secondary_h, 0.22, 0.16)
        };

        let tertiary_h = (h + 82.0) % 360.0;
        let tertiary = if dark {
            hsl_to_rgb(tertiary_h, 0.36, 0.78)
        } else {
            hsl_to_rgb(tertiary_h, 0.38, 0.42)
        };
        let tertiary_container = if dark {
            hsl_to_rgb(tertiary_h, 0.24, 0.26)
        } else {
            hsl_to_rgb(tertiary_h, 0.30, 0.90)
        };
        let on_tertiary = if dark {
            hsl_to_rgb(tertiary_h, 0.25, 0.14)
        } else {
            Color32::from_rgb(255, 255, 255)
        };
        let on_tertiary_container = if dark {
            hsl_to_rgb(tertiary_h, 0.16, 0.93)
        } else {
            hsl_to_rgb(tertiary_h, 0.24, 0.16)
        };

        // Neutral / neutral-variant surfaces.
        let neutral_h = h;
        let neutral_chroma = if dark { 0.07 } else { 0.10 };
        let nv_chroma = if dark { 0.09 } else { 0.12 };

        let background = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.072)
        } else {
            hsl_to_rgb(neutral_h, neutral_chroma + 0.06, 0.988)
        };
        let surface_dim = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.090)
        } else {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.930)
        };
        let surface = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.108)
        } else {
            hsl_to_rgb(neutral_h, neutral_chroma + 0.02, 0.978)
        };
        let surface_bright = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.170)
        } else {
            hsl_to_rgb(neutral_h, neutral_chroma + 0.02, 0.996)
        };
        let surface_container_lowest = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.058)
        } else {
            Color32::from_rgb(255, 255, 255)
        };
        let surface_container_low = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.128)
        } else {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.962)
        };
        let surface_container = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.155)
        } else {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.944)
        };
        let surface_container_high = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.190)
        } else {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.922)
        };
        let surface_container_highest = if dark {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.228)
        } else {
            hsl_to_rgb(neutral_h, neutral_chroma, 0.898)
        };

        let on_surface = if dark {
            Color32::from_rgb(236, 239, 246)
        } else {
            Color32::from_rgb(25, 28, 34)
        };
        let on_surface_variant = if dark {
            Color32::from_rgb(184, 191, 205)
        } else {
            Color32::from_rgb(72, 78, 92)
        };
        let outline = if dark {
            hsl_to_rgb(neutral_h, nv_chroma * 0.8, 0.52)
        } else {
            hsl_to_rgb(neutral_h, nv_chroma * 0.7, 0.58)
        };
        let outline_variant = if dark {
            hsl_to_rgb(neutral_h, nv_chroma, 0.34)
        } else {
            hsl_to_rgb(neutral_h, nv_chroma * 0.9, 0.80)
        };

        let inverse_surface = if dark {
            hsl_to_rgb(neutral_h, 0.06, 0.92)
        } else {
            hsl_to_rgb(neutral_h, 0.08, 0.20)
        };
        let inverse_on_surface = if dark {
            hsl_to_rgb(neutral_h, 0.06, 0.18)
        } else {
            hsl_to_rgb(neutral_h, 0.05, 0.95)
        };
        let inverse_primary = if dark {
            hsl_to_rgb(h, (sat * 0.70).clamp(0.16, 0.85), 0.42)
        } else {
            hsl_to_rgb(h, (sat * 0.70).clamp(0.16, 0.85), 0.78)
        };

        let scrim = Color32::from_rgba_unmultiplied(0, 0, 0, if dark { 140 } else { 90 });
        let shadow = Color32::from_rgba_unmultiplied(0, 0, 0, if dark { 160 } else { 60 });

        // Liquid glass: translucent-tinted layers with a soft border/highlight.
        // Egui has no backdrop blur, so we simulate depth with layered alpha + tint.
        let glass_tint = if dark {
            mix(surface_container_high, primary, 0.06)
        } else {
            mix(Color32::from_rgb(255, 255, 255), primary, 0.03)
        };
        let glass = with_alpha(glass_tint, if dark { 176 } else { 204 });
        let glass_border = if dark {
            with_alpha(mix(outline, primary, 0.25), 72)
        } else {
            with_alpha(mix(outline, primary, 0.15), 78)
        };
        let glass_highlight = if dark {
            Color32::from_rgba_unmultiplied(255, 255, 255, 18)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 170)
        };
        let glass_shadow = if dark {
            Color32::from_rgba_unmultiplied(0, 0, 0, 70)
        } else {
            Color32::from_rgba_unmultiplied(20, 24, 32, 24)
        };
        let glass_panel = with_alpha(mix(surface_container_high, glass_tint, 0.35), if dark { 188 } else { 214 });
        let glass_panel_hover = with_alpha(mix(glass_panel, primary, if dark { 0.10 } else { 0.06 }), if dark { 205 } else { 228 });
        let glass_panel_active = with_alpha(mix(glass_panel, primary, if dark { 0.16 } else { 0.10 }), if dark { 225 } else { 238 });

        // Status roles with containers (readable in both themes).
        let ok = if dark { Color32::from_rgb(141, 218, 166) } else { Color32::from_rgb(38, 142, 85) };
        let on_ok = if dark { Color32::from_rgb(10, 44, 24) } else { Color32::from_rgb(255, 255, 255) };
        let ok_container = if dark { Color32::from_rgb(28, 72, 48) } else { Color32::from_rgb(214, 245, 226) };

        let warn = if dark { Color32::from_rgb(245, 201, 120) } else { Color32::from_rgb(176, 112, 20) };
        let on_warn = if dark { Color32::from_rgb(52, 35, 8) } else { Color32::from_rgb(255, 255, 255) };
        let warn_container = if dark { Color32::from_rgb(82, 62, 28) } else { Color32::from_rgb(252, 238, 210) };

        let error = if dark { Color32::from_rgb(255, 138, 128) } else { Color32::from_rgb(186, 44, 44) };
        let on_error = if dark { Color32::from_rgb(64, 14, 14) } else { Color32::from_rgb(255, 255, 255) };
        let error_container = if dark { Color32::from_rgb(92, 36, 36) } else { Color32::from_rgb(255, 226, 224) };

        // State layers (used as overlays/fills depending on widget).
        let state_base = if dark { Color32::from_rgb(255, 255, 255) } else { primary };
        let state_hover = with_alpha(state_base, if dark { 14 } else { 16 });
        let state_pressed = with_alpha(state_base, if dark { 28 } else { 28 });
        let state_focus = with_alpha(primary, if dark { 36 } else { 30 });
        let state_dragged = with_alpha(state_base, if dark { 24 } else { 24 });

        let disabled_container = with_alpha(on_surface, if dark { 20 } else { 18 });
        let disabled_content = with_alpha(on_surface, if dark { 96 } else { 110 });

        Self {
            dark,
            primary,
            on_primary,
            on_primary_container,
            primary_container,
            secondary,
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
            ok,
            on_ok,
            ok_container,
            warn,
            on_warn,
            warn_container,
            error,
            on_error,
            error_container,
            state_hover,
            state_pressed,
            state_focus,
            state_dragged,
            disabled_container,
            disabled_content,
        }
    }

    /// Default CoreIDE seed (calm blue).
    pub fn coreide_default(dark: bool) -> Self {
        Self::from_seed([122, 162, 247], dark)
    }

    /// Surface color by elevation/role. Useful for consistent layering.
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

    /// A subtle border for a surface, slightly stronger for elevated glass.
    pub fn border_for(&self, level: SurfaceLevel) -> Color32 {
        match level {
            SurfaceLevel::Overlay => self.glass_border,
            SurfaceLevel::ContainerHigh | SurfaceLevel::ContainerHighest => self.outline_variant,
            _ => with_alpha(self.outline_variant, if self.dark { 170 } else { 210 }),
        }
    }

    /// State overlay color for the given kind.
    pub fn state(&self, kind: StateKind) -> Color32 {
        match kind {
            StateKind::Hover => self.state_hover,
            StateKind::Pressed => self.state_pressed,
            StateKind::Focus => self.state_focus,
            StateKind::Dragged => self.state_dragged,
            StateKind::Disabled => self.disabled_container,
        }
    }

    /// Pick a readable foreground for a solid background.
    pub fn on_color(&self, bg: Color32) -> Color32 {
        contrasting_on(bg, self.on_surface, if self.dark { Color32::from_rgb(16, 18, 22) } else { Color32::from_rgb(250, 251, 253) })
    }

    /// Glass style preset for panels/popovers.
    pub fn glass_style(&self, kind: GlassKind) -> GlassStyle {
        match kind {
            GlassKind::Sidebar => GlassStyle {
                fill: with_alpha(self.glass_panel, if self.dark { 170 } else { 210 }),
                stroke: self.glass_border,
                highlight: self.glass_highlight,
                shadow: self.glass_shadow,
                radius: UiTokens::RADIUS.lg,
            },
            GlassKind::Panel => GlassStyle {
                fill: self.glass_panel,
                stroke: self.glass_border,
                highlight: self.glass_highlight,
                shadow: self.glass_shadow,
                radius: UiTokens::RADIUS.lg,
            },
            GlassKind::Popover => GlassStyle {
                fill: with_alpha(mix(self.glass_panel, self.surface_container_highest, 0.25), if self.dark { 220 } else { 236 }),
                stroke: with_alpha(mix(self.glass_border, self.primary, 0.10), 110),
                highlight: with_alpha(self.glass_highlight, if self.dark { 24 } else { 190 }),
                shadow: self.shadow,
                radius: UiTokens::RADIUS.xl,
            },
            GlassKind::Modal => GlassStyle {
                fill: with_alpha(mix(self.surface_container_high, self.background, 0.25), if self.dark { 235 } else { 245 }),
                stroke: self.outline_variant,
                highlight: with_alpha(self.glass_highlight, if self.dark { 18 } else { 160 }),
                shadow: self.shadow,
                radius: UiTokens::RADIUS.xl,
            },
        }
    }

    /// Suggested semantic palette for charts/badges/accents.
    pub fn accent_palette(&self) -> [Color32; 6] {
        [self.primary, self.secondary, self.tertiary, self.ok, self.warn, self.error]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum SurfaceLevel {
    App,
    Base,
    Sunken,
    ContainerLow,
    Container,
    ContainerHigh,
    ContainerHighest,
    Overlay,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum StateKind {
    Hover,
    Pressed,
    Focus,
    Dragged,
    Disabled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum GlassKind {
    Sidebar,
    Panel,
    Popover,
    Modal,
}

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct GlassStyle {
    pub fill: Color32,
    pub stroke: Color32,
    pub highlight: Color32,
    pub shadow: Color32,
    pub radius: u8,
}

/// UI design tokens (spacing, radius, typography, elevation, motion).
/// Kept as constants so UI code can share a consistent rhythm.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct UiTokens;

impl UiTokens {
    pub const SPACING: SpacingTokens = SpacingTokens {
        xxs: 2.0,
        xs: 4.0,
        sm: 8.0,
        md: 12.0,
        lg: 16.0,
        xl: 24.0,
        xxl: 32.0,
    };

    pub const RADIUS: RadiusTokens = RadiusTokens {
        xs: 6,
        sm: 10,
        md: 12,
        lg: 16,
        xl: 20,
        pill: 255,
    };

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

    pub const ELEVATION: ElevationTokens = ElevationTokens {
        level0: 0.0,
        level1: 1.0,
        level2: 2.0,
        level3: 4.0,
        level4: 8.0,
    };

    pub const MOTION_MS: MotionTokens = MotionTokens {
        fast: 90,
        base: 140,
        slow: 220,
    };
}

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct SpacingTokens {
    pub xxs: f32,
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
    pub xxl: f32,
}

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct RadiusTokens {
    pub xs: u8,
    pub sm: u8,
    pub md: u8,
    pub lg: u8,
    pub xl: u8,
    pub pill: u8,
}

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct TypographyTokens {
    pub micro: f32,
    pub caption: f32,
    pub body_sm: f32,
    pub body: f32,
    pub title_sm: f32,
    pub title: f32,
    pub headline: f32,
    pub code: f32,
}

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct ElevationTokens {
    pub level0: f32,
    pub level1: f32,
    pub level2: f32,
    pub level3: f32,
    pub level4: f32,
}

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct MotionTokens {
    pub fast: u16,
    pub base: u16,
    pub slow: u16,
}

// ---------------------------
// Color helpers
// ---------------------------

pub fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 * inv + b.r() as f32 * t).round().clamp(0.0, 255.0) as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round().clamp(0.0, 255.0) as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round().clamp(0.0, 255.0) as u8,
        (a.a() as f32 * inv + b.a() as f32 * t).round().clamp(0.0, 255.0) as u8,
    )
}

pub fn lighten(color: Color32, amount: f32) -> Color32 {
    let (h, s, l) = rgb_to_hsl(color);
    let l = (l + amount).clamp(0.0, 1.0);
    with_alpha(hsl_to_rgb(h, s, l), color.a())
}

pub fn darken(color: Color32, amount: f32) -> Color32 {
    lighten(color, -amount)
}

/// Relative luminance (sRGB) for quick contrast decisions.
pub fn luminance(color: Color32) -> f32 {
    fn channel(v: u8) -> f32 {
        let x = v as f32 / 255.0;
        if x <= 0.03928 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
    }
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

/// Pick light or dark foreground based on background luminance.
pub fn contrasting_on(bg: Color32, light: Color32, dark: Color32) -> Color32 {
    // Threshold tuned for UI surfaces (not strict WCAG for all cases, but practical).
    if luminance(bg) > 0.52 { dark } else { light }
}

/// Compose a state overlay over a base color.
pub fn apply_state(base: Color32, overlay: Color32) -> Color32 {
    // Alpha blend overlay over base.
    let oa = overlay.a() as f32 / 255.0;
    let inv = 1.0 - oa;
    Color32::from_rgb(
        (base.r() as f32 * inv + overlay.r() as f32 * oa).round().clamp(0.0, 255.0) as u8,
        (base.g() as f32 * inv + overlay.g() as f32 * oa).round().clamp(0.0, 255.0) as u8,
        (base.b() as f32 * inv + overlay.b() as f32 * oa).round().clamp(0.0, 255.0) as u8,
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
        ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}
