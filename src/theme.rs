use eframe::egui::Color32;

#[derive(Clone, Debug)]
pub struct MaterialTheme {
    pub dark: bool,
    pub primary: Color32,
    pub on_primary_container: Color32,
    pub primary_container: Color32,
    pub secondary_container: Color32,
    pub on_secondary_container: Color32,
    pub background: Color32,
    pub surface: Color32,
    pub surface_container_low: Color32,
    pub surface_container: Color32,
    pub surface_container_high: Color32,
    pub on_surface: Color32,
    pub on_surface_variant: Color32,
    pub outline_variant: Color32,
    pub ok: Color32,
    pub warn: Color32,
}

impl MaterialTheme {
    pub fn from_seed(seed: [u8; 3], dark: bool) -> Self {
        let seed = Color32::from_rgb(seed[0], seed[1], seed[2]);
        let (h, s, _l) = rgb_to_hsl(seed);
        let primary = if dark { hsl_to_rgb(h, (s * 0.85).clamp(0.2, 0.9), 0.72) } else { hsl_to_rgb(h, (s * 0.90).clamp(0.2, 0.9), 0.40) };
        let primary_container = if dark { hsl_to_rgb(h, (s * 0.55).clamp(0.15, 0.8), 0.28) } else { hsl_to_rgb(h, (s * 0.60).clamp(0.15, 0.8), 0.86) };
        let on_primary_container = if dark { hsl_to_rgb(h, (s * 0.35).clamp(0.05, 0.7), 0.92) } else { hsl_to_rgb(h, (s * 0.45).clamp(0.05, 0.7), 0.12) };

        let secondary_h = (h + 20.0) % 360.0;
        let secondary_container = if dark { hsl_to_rgb(secondary_h, 0.20, 0.26) } else { hsl_to_rgb(secondary_h, 0.25, 0.88) };
        let on_secondary_container = if dark { hsl_to_rgb(secondary_h, 0.20, 0.90) } else { hsl_to_rgb(secondary_h, 0.20, 0.18) };

        let neutral_h = h;
        let background = if dark { hsl_to_rgb(neutral_h, 0.10, 0.08) } else { hsl_to_rgb(neutral_h, 0.15, 0.98) };
        let surface = if dark { hsl_to_rgb(neutral_h, 0.10, 0.10) } else { hsl_to_rgb(neutral_h, 0.12, 0.96) };
        let surface_container_low = if dark { hsl_to_rgb(neutral_h, 0.10, 0.12) } else { hsl_to_rgb(neutral_h, 0.10, 0.94) };
        let surface_container = if dark { hsl_to_rgb(neutral_h, 0.10, 0.15) } else { hsl_to_rgb(neutral_h, 0.10, 0.92) };
        let surface_container_high = if dark { hsl_to_rgb(neutral_h, 0.10, 0.19) } else { hsl_to_rgb(neutral_h, 0.10, 0.89) };

        let on_surface = if dark { Color32::from_rgb(230, 232, 239) } else { Color32::from_rgb(28, 30, 36) };
        let on_surface_variant = if dark { Color32::from_rgb(170, 176, 190) } else { Color32::from_rgb(78, 84, 98) };
        let outline_variant = if dark { hsl_to_rgb(neutral_h, 0.10, 0.28) } else { hsl_to_rgb(neutral_h, 0.10, 0.78) };

        Self {
            dark,
            primary,
            on_primary_container,
            primary_container,
            secondary_container,
            on_secondary_container,
            background,
            surface,
            surface_container_low,
            surface_container,
            surface_container_high,
            on_surface,
            on_surface_variant,
            outline_variant,
            ok: Color32::from_rgb(139, 213, 160),
            warn: Color32::from_rgb(224, 175, 104),
        }
    }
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
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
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
