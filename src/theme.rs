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
    pub on_secondary: Color32,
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
    pub surface_tint: Color32,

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
    /// Card-level glass (between panel and modal in emphasis).
    pub glass_card: Color32,
    /// Modal/dialog glass (most opaque/elevated glass layer).
    pub glass_modal: Color32,
    /// Top sheen tint for glass gradients (light upper edge).
    pub glass_sheen_top: Color32,
    /// Bottom sheen tint for glass gradients (slightly deeper lower edge).
    pub glass_sheen_bottom: Color32,
    /// Subtle inner glow for active/focused elements.
    pub glass_inner_glow: Color32,
    /// Soft outer shadow for panels/cards.
    pub shadow_soft: Color32,
    /// Stronger outer shadow for popovers/modals.
    pub shadow_strong: Color32,

    // Accent gradient stops (for primary buttons / accent surfaces)
    pub accent_gradient_top: Color32,
    pub accent_gradient_bottom: Color32,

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
    pub state_selected: Color32,
    pub disabled_container: Color32,
    pub disabled_content: Color32,
}

#[allow(dead_code)]
impl MaterialTheme {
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
            mix(Color32::from_rgb(255, 255, 255), primary, 0.025)
        };
        let glass = with_alpha(glass_tint, if dark { 188 } else { 214 });
        let glass_border = if dark {
            with_alpha(mix(outline_variant, primary, 0.18), 132)
        } else {
            with_alpha(mix(outline_variant, primary, 0.12), 155)
        };
        let glass_highlight = if dark {
            Color32::from_rgba_unmultiplied(255, 255, 255, 20)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 170)
        };
        let glass_shadow = if dark {
            Color32::from_rgba_unmultiplied(0, 0, 0, 76)
        } else {
            Color32::from_rgba_unmultiplied(24, 28, 36, 24)
        };
        let glass_panel = with_alpha(
            mix(surface_container_high, glass_tint, 0.30),
            if dark { 202 } else { 226 },
        );
        let glass_panel_hover = with_alpha(
            mix(glass_panel, primary, if dark { 0.08 } else { 0.05 }),
            if dark { 220 } else { 236 },
        );
        let glass_panel_active = with_alpha(
            mix(glass_panel, primary, if dark { 0.14 } else { 0.09 }),
            if dark { 236 } else { 244 },
        );

        // Multi-layer glass stack (window -> panel -> card -> modal).
        let glass_card = with_alpha(
            mix(glass_panel, surface_container_highest, if dark { 0.22 } else { 0.18 }),
            if dark { 214 } else { 232 },
        );
        let glass_modal = with_alpha(
            mix(surface_container_high, background, 0.14),
            if dark { 242 } else { 246 },
        );
        let glass_sheen_top = if dark {
            Color32::from_rgba_unmultiplied(255, 255, 255, 26)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 188)
        };
        let glass_sheen_bottom = if dark {
            Color32::from_rgba_unmultiplied(0, 0, 0, 34)
        } else {
            Color32::from_rgba_unmultiplied(40, 48, 64, 14)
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
            Color32::from_rgb(46, 125, 82)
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
            Color32::from_rgb(156, 108, 28)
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
        let state_selected = with_alpha(primary, if dark { 40 } else { 30 });

        // Disabled: muted but still legible (WCAG exempts inactive controls,
        // but we keep them discernible on glass/surface layers).
        let disabled_container = with_alpha(on_surface, if dark { 24 } else { 20 });
        let disabled_content = with_alpha(on_surface, if dark { 168 } else { 158 });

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
            state_hover,
            state_pressed,
            state_focus,
            state_dragged,
            state_selected,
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
            SurfaceLevel::ContainerHigh | SurfaceLevel::ContainerHighest => {
                with_alpha(self.outline_variant, if self.dark { 210 } else { 225 })
            }
            _ => with_alpha(self.outline_variant, if self.dark { 175 } else { 205 }),
        }
    }

    /// State overlay color for the given kind.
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

    /// Pick a readable foreground for a solid background.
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

    /// Primary text color for a glass layer (composited over a typical backdrop),
    /// chosen by contrast ratio so it stays readable in both themes.
    pub fn on_glass(&self, kind: GlassKind) -> Color32 {
        let bg = self.effective_glass_bg(kind);
        let preferred = self.on_surface;
        if contrast_ratio(preferred, bg) >= 4.5 {
            preferred
        } else {
            self.on_color(bg)
        }
    }

    /// Secondary/muted text color for a glass layer, kept readable (>= ~3.8:1 when possible).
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

    /// Approximate effective opaque background for a glass layer.
    /// Useful for contrast checks (glass is translucent in tokens, opaque in effect varies).
    pub fn effective_glass_bg(&self, kind: GlassKind) -> Color32 {
        let behind = match kind {
            GlassKind::Sidebar | GlassKind::Panel => self.surface_container,
            GlassKind::Popover => self.surface_container_high,
            GlassKind::Modal => self.surface_container_low,
        };
        composite_over(self.glass_fill(kind), behind)
    }

    /// Glass style preset for panels/popovers.
    pub fn glass_style(&self, kind: GlassKind) -> GlassStyle {
        match kind {
            GlassKind::Sidebar => GlassStyle {
                fill: with_alpha(self.glass_panel, if self.dark { 184 } else { 218 }),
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
                fill: with_alpha(
                    mix(self.glass_panel, self.surface_container_highest, 0.24),
                    if self.dark { 228 } else { 240 },
                ),
                stroke: with_alpha(mix(self.glass_border, self.primary, 0.10), 132),
                highlight: with_alpha(self.glass_highlight, if self.dark { 24 } else { 185 }),
                shadow: self.shadow,
                radius: UiTokens::RADIUS.xl,
            },
            GlassKind::Modal => GlassStyle {
                fill: self.glass_modal,
                stroke: with_alpha(self.outline_variant, if self.dark { 210 } else { 225 }),
                highlight: with_alpha(self.glass_highlight, if self.dark { 18 } else { 160 }),
                shadow: self.shadow,
                radius: UiTokens::RADIUS.xl,
            },
        }
    }

    /// Suggested semantic palette for charts/badges/accents.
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

    /// Foreground/content color for semantic status fills.
    pub fn on_status(&self, kind: StatusKind) -> Color32 {
        match kind {
            StatusKind::Ok => self.on_ok,
            StatusKind::Warn => self.on_warn,
            StatusKind::Error => self.on_error,
        }
    }

    /// Base semantic status color (for icons/text on neutral surfaces).
    pub fn status_color(&self, kind: StatusKind) -> Color32 {
        match kind {
            StatusKind::Ok => self.ok,
            StatusKind::Warn => self.warn,
            StatusKind::Error => self.error,
        }
    }

    /// Container fill for semantic statuses.
    pub fn status_container(&self, kind: StatusKind) -> Color32 {
        match kind {
            StatusKind::Ok => self.ok_container,
            StatusKind::Warn => self.warn_container,
            StatusKind::Error => self.error_container,
        }
    }

    /// Readable text/icon color on top of a semantic status container.
    pub fn on_status_container(&self, kind: StatusKind) -> Color32 {
        let bg = self.status_container(kind);
        let preferred = match kind {
            StatusKind::Ok => mix(self.ok, self.on_surface, if self.dark { 0.35 } else { 0.55 }),
            StatusKind::Warn => mix(self.warn, self.on_surface, if self.dark { 0.35 } else { 0.60 }),
            StatusKind::Error => mix(self.error, self.on_surface, if self.dark { 0.35 } else { 0.55 }),
        };
        if contrast_ratio(preferred, bg) >= 4.5 {
            preferred
        } else {
            self.on_color(bg)
        }
    }

    /// Focus ring/stroke color with enough visibility on layered surfaces.
    /// Tuned for >=3:1 non-text contrast against typical glass/surface backgrounds.
    pub fn focus_ring(&self) -> Color32 {
        with_alpha(self.primary, if self.dark { 220 } else { 200 })
    }

    /// Slightly subtler focus ring for dense controls.
    pub fn focus_ring_subtle(&self) -> Color32 {
        with_alpha(self.primary, if self.dark { 160 } else { 145 })
    }

    /// Strong focus ring for high-emphasis or keyboard-only contexts.
    pub fn focus_ring_strong(&self) -> Color32 {
        with_alpha(mix(self.primary, self.on_surface, if self.dark { 0.10 } else { 0.05 }), 245)
    }

    /// Convenience: hover overlay applied over a base fill.
    pub fn hovered(&self, base: Color32) -> Color32 {
        apply_state(base, self.state_hover)
    }

    /// Convenience: pressed overlay applied over a base fill.
    pub fn pressed(&self, base: Color32) -> Color32 {
        apply_state(base, self.state_pressed)
    }

    /// Convenience: selected overlay applied over a base fill.
    pub fn selected(&self, base: Color32) -> Color32 {
        apply_state(base, self.state_selected)
    }

    /// Disabled text color that stays discernible on the given background.
    /// (Disabled controls are exempt from WCAG contrast minimums, but should remain legible.)
    pub fn disabled_text_on(&self, bg: Color32) -> Color32 {
        let candidate = composite_over(self.disabled_content, bg);
        // Ensure at least a modest contrast so it doesn't disappear on glass.
        if contrast_ratio(candidate, bg) >= 2.8 {
            return self.disabled_content;
        }
        with_alpha(self.on_surface, if self.dark { 185 } else { 175 })
    }

    /// Disabled fill for controls placed on a surface.
    pub fn disabled_fill(&self, base: Color32) -> Color32 {
        apply_state(base, self.disabled_container)
    }

    /// Multi-layer glass fill for a specific role.
    /// This complements `glass_style` with explicit layer tokens.
    pub fn glass_fill(&self, kind: GlassKind) -> Color32 {
        match kind {
            GlassKind::Sidebar => with_alpha(self.glass_panel, if self.dark { 184 } else { 218 }),
            GlassKind::Panel => self.glass_panel,
            GlassKind::Popover => with_alpha(
                mix(self.glass_panel, self.surface_container_highest, 0.24),
                if self.dark { 228 } else { 240 },
            ),
            GlassKind::Modal => self.glass_modal,
        }
    }

    /// Glass gradient stops for "liquid" surfaces: light top edge, slightly deeper bottom.
    /// Intended for manual painting (egui has no native backdrop blur/gradient fill helper here).
    pub fn glass_gradient(&self, kind: GlassKind) -> GlassGradient {
        let base = self.glass_fill(kind);
        let top = mix(self.glass_sheen_top, base, if self.dark { 0.72 } else { 0.55 });
        let bottom = mix(self.glass_sheen_bottom, base, if self.dark { 0.78 } else { 0.86 });
        let edge = with_alpha(
            mix(Color32::from_rgb(255, 255, 255), self.glass_highlight, 0.35),
            if self.dark { 34 } else { 150 },
        );
        GlassGradient { top, bottom, edge }
    }

    /// Accent gradient for primary/selected surfaces (specular "glass" sheen).
    pub fn accent_gradient(&self) -> AccentGradient {
        AccentGradient {
            top: self.accent_gradient_top,
            bottom: self.accent_gradient_bottom,
            sheen: with_alpha(
                Color32::from_rgb(255, 255, 255),
                if self.dark { 34 } else { 96 },
            ),
            border: with_alpha(mix(self.primary, Color32::from_rgb(255, 255, 255), 0.25), if self.dark { 120 } else { 150 }),
        }
    }

    /// Softer accent gradient for secondary/tinted surfaces.
    pub fn accent_gradient_subtle(&self) -> AccentGradient {
        let base_top = mix(self.glass_panel, self.primary, if self.dark { 0.10 } else { 0.06 });
        let base_bottom = mix(self.glass_panel, self.primary, if self.dark { 0.18 } else { 0.10 });
        AccentGradient {
            top: with_alpha(base_top, if self.dark { 220 } else { 236 }),
            bottom: with_alpha(base_bottom, if self.dark { 235 } else { 244 }),
            sheen: with_alpha(Color32::from_rgb(255, 255, 255), if self.dark { 18 } else { 70 }),
            border: with_alpha(mix(self.glass_border, self.primary, 0.20), if self.dark { 120 } else { 140 }),
        }
    }

    /// Outer shadow spec for a surface kind.
    pub fn shadow_spec(&self, kind: ShadowKind) -> ShadowSpec {
        match kind {
            ShadowKind::Panel => ShadowSpec {
                color: self.shadow_soft,
                blur: 18,
                spread: 0,
                offset_y: 8,
            },
            ShadowKind::Popover => ShadowSpec {
                color: self.shadow_strong,
                blur: 28,
                spread: 0,
                offset_y: 14,
            },
            ShadowKind::Modal => ShadowSpec {
                color: with_alpha(self.shadow_strong, if self.dark { 150 } else { 56 }),
                blur: 36,
                spread: 0,
                offset_y: 18,
            },
        }
    }

    /// Inner glow for active/selected interactive elements.
    pub fn inner_glow(&self, emphasized: bool) -> Color32 {
        if emphasized {
            with_alpha(
                mix(self.primary, Color32::from_rgb(255, 255, 255), if self.dark { 0.18 } else { 0.28 }),
                if self.dark { 42 } else { 48 },
            )
        } else {
            self.glass_inner_glow
        }
    }

    /// Border color for interactive states.
    pub fn interactive_stroke(&self, state: InteractiveState) -> Color32 {
        match state {
            InteractiveState::Rest => self.glass_border,
            InteractiveState::Hover => with_alpha(mix(self.glass_border, self.primary, 0.35), if self.dark { 150 } else { 165 }),
            InteractiveState::Active => with_alpha(mix(self.primary, self.glass_highlight, 0.20), if self.dark { 170 } else { 150 }),
            InteractiveState::Focused => self.focus_ring(),
            InteractiveState::Disabled => with_alpha(self.outline_variant, if self.dark { 90 } else { 120 }),
        }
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
    Selected,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum StatusKind {
    Ok,
    Warn,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ShadowKind {
    Panel,
    Popover,
    Modal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum InteractiveState {
    Rest,
    Hover,
    Active,
    Focused,
    Disabled,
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

/// Gradient stops for a glass surface (top/bottom) + edge highlight.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct GlassGradient {
    pub top: Color32,
    pub bottom: Color32,
    pub edge: Color32,
}

/// Accent gradient for primary actions.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct AccentGradient {
    pub top: Color32,
    pub bottom: Color32,
    pub sheen: Color32,
    pub border: Color32,
}

/// Shadow recipe (for egui Shadow / manual painting).
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct ShadowSpec {
    pub color: Color32,
    pub blur: u8,
    pub spread: u8,
    pub offset_y: i8,
}

/// UI design tokens (spacing, radius, typography, elevation, motion).
/// Kept as constants so UI code can share a consistent rhythm.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct UiTokens;

#[allow(dead_code)]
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

    /// Role-based type scale with line heights (px). `tabular` marks numeric/data roles
    /// that should prefer tabular figures where the font/runtime supports it.
    pub const TYPE_ROLE: TypographyRoleTokens = TypographyRoleTokens {
        micro: TypeRoleSpec { size: 11.0, line_height: 14.0, tabular: false },
        caption: TypeRoleSpec { size: 12.0, line_height: 16.0, tabular: false },
        body: TypeRoleSpec { size: 14.0, line_height: 20.0, tabular: false },
        body_sm: TypeRoleSpec { size: 13.0, line_height: 18.0, tabular: false },
        title_sm: TypeRoleSpec { size: 16.0, line_height: 22.0, tabular: false },
        title: TypeRoleSpec { size: 20.0, line_height: 28.0, tabular: false },
        headline: TypeRoleSpec { size: 24.0, line_height: 32.0, tabular: false },
        code: TypeRoleSpec { size: 13.0, line_height: 18.0, tabular: false },
        code_sm: TypeRoleSpec { size: 12.0, line_height: 16.0, tabular: false },
        metric: TypeRoleSpec { size: 20.0, line_height: 24.0, tabular: true },
        line_number: TypeRoleSpec { size: 12.0, line_height: 16.0, tabular: true },
    };

    /// Extra role tokens (additive; keep TYPE_ROLE stable for existing consumers).
    pub const TYPE_LABEL: TypeRoleSpec = TypeRoleSpec { size: 12.0, line_height: 16.0, tabular: false };
    pub const TYPE_BUTTON: TypeRoleSpec = TypeRoleSpec { size: 13.0, line_height: 16.0, tabular: false };
    pub const TYPE_OVERLINE: TypeRoleSpec = TypeRoleSpec { size: 11.0, line_height: 14.0, tabular: false };
    pub const TYPE_STATUS: TypeRoleSpec = TypeRoleSpec { size: 12.0, line_height: 16.0, tabular: true };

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

/// A single type role with recommended line height and tabular-numeric hint.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct TypeRoleSpec {
    pub size: f32,
    pub line_height: f32,
    /// Prefer tabular figures for aligned numbers (line numbers, counters, metrics).
    pub tabular: bool,
}

/// Role-based typography tokens for consistent hierarchy.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct TypographyRoleTokens {
    pub micro: TypeRoleSpec,
    pub caption: TypeRoleSpec,
    pub body: TypeRoleSpec,
    pub body_sm: TypeRoleSpec,
    pub title_sm: TypeRoleSpec,
    pub title: TypeRoleSpec,
    pub headline: TypeRoleSpec,
    pub code: TypeRoleSpec,
    pub code_sm: TypeRoleSpec,
    pub metric: TypeRoleSpec,
    pub line_number: TypeRoleSpec,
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

#[allow(dead_code)]
pub fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

#[allow(dead_code)]
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 * inv + b.r() as f32 * t).round().clamp(0.0, 255.0) as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round().clamp(0.0, 255.0) as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round().clamp(0.0, 255.0) as u8,
        (a.a() as f32 * inv + b.a() as f32 * t)
            .round()
            .clamp(0.0, 255.0) as u8,
    )
}

#[allow(dead_code)]
pub fn lighten(color: Color32, amount: f32) -> Color32 {
    let (h, s, l) = rgb_to_hsl(color);
    let l = (l + amount).clamp(0.0, 1.0);
    with_alpha(hsl_to_rgb(h, s, l), color.a())
}

#[allow(dead_code)]
pub fn darken(color: Color32, amount: f32) -> Color32 {
    lighten(color, -amount)
}

/// Relative luminance (sRGB) for quick contrast decisions.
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

/// WCAG contrast ratio between two colors (alpha ignored, treated as opaque).
#[allow(dead_code)]
pub fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    let la = luminance(a);
    let lb = luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Pick light or dark foreground based on contrast, not just luminance threshold.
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

/// Ensure a foreground has at least `min_ratio` contrast against background.
/// Returns `preferred` when it passes; otherwise picks the better of light/dark fallbacks.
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

/// Alpha-composite a foreground color over an opaque background.
#[allow(dead_code)]
pub fn composite_over(fg: Color32, bg: Color32) -> Color32 {
    let a = fg.a() as f32 / 255.0;
    let inv = 1.0 - a;
    Color32::from_rgb(
        (fg.r() as f32 * a + bg.r() as f32 * inv).round().clamp(0.0, 255.0) as u8,
        (fg.g() as f32 * a + bg.g() as f32 * inv).round().clamp(0.0, 255.0) as u8,
        (fg.b() as f32 * a + bg.b() as f32 * inv).round().clamp(0.0, 255.0) as u8,
    )
}

/// Compose a state overlay over a base color.
#[allow(dead_code)]
pub fn apply_state(base: Color32, overlay: Color32) -> Color32 {
    // Alpha blend overlay over base.
    let oa = overlay.a() as f32 / 255.0;
    let inv = 1.0 - oa;
    Color32::from_rgb(
        (base.r() as f32 * inv + overlay.r() as f32 * oa)
            .round()
            .clamp(0.0, 255.0) as u8,
        (base.g() as f32 * inv + overlay.g() as f32 * oa)
            .round()
            .clamp(0.0, 255.0) as u8,
        (base.b() as f32 * inv + overlay.b() as f32 * oa)
            .round()
            .clamp(0.0, 255.0) as u8,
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
