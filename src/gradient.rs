use serde::{Deserialize, Serialize};

/// Ported from zen-browser/desktop/src/zen/spaces/ZenGradientGenerator.mjs
pub const GRADIENT_STOPS: usize = 12;
pub const DARK_UNDERLAY: [f64; 3] = [19.0, 19.0, 19.0];
pub const LIGHT_UNDERLAY: [f64; 3] = [255.0, 255.0, 255.0];
pub const BLANK_DARK_COLORS: [[u8; 3]; 2] = [[9, 9, 29], [21, 9, 28]];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkspaceTheme {
    pub name: String,
    pub stops: Vec<[u8; 3]>,
    pub angle: i32,
    pub opacity: f32,
    pub grain: f32,
    pub dark_mode: bool,
}

impl Default for WorkspaceTheme {
    fn default() -> Self {
        preset_themes()
            .into_iter()
            .next()
            .expect("non-empty presets")
    }
}

pub fn preset_themes() -> Vec<WorkspaceTheme> {
    vec![
        WorkspaceTheme {
            name: "Zen Midnight".to_string(),
            stops: vec![[9, 9, 29], [21, 9, 28]],
            angle: -30,
            opacity: 0.72,
            grain: 0.625,
            dark_mode: true,
        },
        WorkspaceTheme {
            name: "Zen Dusk".to_string(),
            stops: vec![[36, 18, 54], [122, 46, 72]],
            angle: -30,
            opacity: 0.68,
            grain: 0.625,
            dark_mode: true,
        },
        WorkspaceTheme {
            name: "Zen Forest".to_string(),
            stops: vec![[12, 34, 28], [32, 82, 62]],
            angle: -25,
            opacity: 0.70,
            grain: 0.55,
            dark_mode: true,
        },
        WorkspaceTheme {
            name: "Zen Ocean".to_string(),
            stops: vec![[10, 28, 52], [22, 78, 114]],
            angle: -35,
            opacity: 0.70,
            grain: 0.55,
            dark_mode: true,
        },
        WorkspaceTheme {
            name: "Zen Amber".to_string(),
            stops: vec![[44, 22, 16], [148, 72, 42]],
            angle: -30,
            opacity: 0.65,
            grain: 0.60,
            dark_mode: true,
        },
        WorkspaceTheme {
            name: "Zen Paper Light".to_string(),
            stops: vec![[224, 224, 238], [248, 233, 228]],
            angle: -30,
            opacity: 0.85,
            grain: 0.40,
            dark_mode: false,
        },
    ]
}

fn to_linear(c: f64) -> f64 {
    let a = c.abs();
    let val = if a <= 0.04045 {
        a / 12.92
    } else {
        ((a + 0.055) / 1.055).powf(2.4)
    };
    c.signum() * val
}

fn to_gamma(c: f64) -> f64 {
    let a = c.abs();
    let val = if a <= 0.003_130_8 {
        a * 12.92
    } else {
        1.055 * a.powf(1.0 / 2.4) - 0.055
    };
    c.signum() * val
}

pub fn srgb_to_linear(channel: f64) -> f64 {
    to_linear(channel / 255.0)
}

pub fn linear_to_srgb(channel: f64) -> f64 {
    (to_gamma(channel) * 255.0).clamp(0.0, 255.0)
}

pub fn rgb_to_oklab(color: [f64; 3]) -> [f64; 3] {
    let lr = srgb_to_linear(color[0]);
    let lg = srgb_to_linear(color[1]);
    let lb = srgb_to_linear(color[2]);

    let l = (0.412_221_470_8 * lr + 0.536_332_536_3 * lg + 0.051_445_992_9 * lb).cbrt();
    let m = (0.211_903_498_2 * lr + 0.680_699_545_1 * lg + 0.107_396_956_6 * lb).cbrt();
    let s = (0.088_302_461_9 * lr + 0.281_718_837_6 * lg + 0.629_978_700_5 * lb).cbrt();

    [
        0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s,
    ]
}

pub fn oklab_to_rgb(lab: [f64; 3]) -> [f64; 3] {
    let (lab_l, lab_a, lab_b) = (lab[0], lab[1], lab[2]);
    let l = (lab_l + 0.396_337_777_4 * lab_a + 0.215_803_757_3 * lab_b).powi(3);
    let m = (lab_l - 0.105_561_345_8 * lab_a - 0.063_854_172_8 * lab_b).powi(3);
    let s = (lab_l - 0.089_484_177_5 * lab_a - 1.291_485_548 * lab_b).powi(3);

    let lr = 4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s;
    let lg = -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s;
    let lb = -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701 * s;

    [linear_to_srgb(lr), linear_to_srgb(lg), linear_to_srgb(lb)]
}

pub fn interpolate_oklab(c1: [u8; 3], c2: [u8; 3], t: f64) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    let lab1 = rgb_to_oklab([c1[0] as f64, c1[1] as f64, c1[2] as f64]);
    let lab2 = rgb_to_oklab([c2[0] as f64, c2[1] as f64, c2[2] as f64]);
    let mixed = [
        lab1[0] + (lab2[0] - lab1[0]) * t,
        lab1[1] + (lab2[1] - lab1[1]) * t,
        lab1[2] + (lab2[2] - lab1[2]) * t,
    ];
    let rgb = oklab_to_rgb(mixed);
    [
        rgb[0].round() as u8,
        rgb[1].round() as u8,
        rgb[2].round() as u8,
    ]
}

fn blend_with_underlay(color: [u8; 3], opacity: f32, dark_mode: bool) -> [u8; 3] {
    let underlay = if dark_mode {
        DARK_UNDERLAY
    } else {
        LIGHT_UNDERLAY
    };
    let alpha = opacity.clamp(0.2, 1.0) as f64;
    let mix = |c: u8, u: f64| -> u8 {
        ((c as f64 * alpha) + (u * (1.0 - alpha)))
            .round()
            .clamp(0.0, 255.0) as u8
    };
    [
        mix(color[0], underlay[0]),
        mix(color[1], underlay[1]),
        mix(color[2], underlay[2]),
    ]
}

pub fn generate_css_gradient(theme: &WorkspaceTheme) -> String {
    let stops = if theme.stops.is_empty() {
        BLANK_DARK_COLORS.to_vec()
    } else if theme.stops.len() == 1 {
        vec![theme.stops[0], theme.stops[0]]
    } else {
        theme.stops.clone()
    };

    let c_start = blend_with_underlay(stops[0], theme.opacity, theme.dark_mode);
    let c_end = blend_with_underlay(stops[stops.len() - 1], theme.opacity, theme.dark_mode);

    let mut css_stops = Vec::with_capacity(GRADIENT_STOPS);
    for i in 0..GRADIENT_STOPS {
        let t = i as f64 / (GRADIENT_STOPS - 1) as f64;
        let c = interpolate_oklab(c_start, c_end, t);
        let pct = (t * 100.0).round() as u32;
        css_stops.push(format!("rgb({}, {}, {}) {}%", c[0], c[1], c[2], pct));
    }

    format!(
        "linear-gradient({}deg, {})",
        theme.angle,
        css_stops.join(", ")
    )
}

pub fn parse_rgb_triple(raw: &str) -> Result<[u8; 3], String> {
    let parts: Vec<&str> = raw.split(',').map(str::trim).collect();
    if parts.len() != 3 {
        return Err(format!("expected R,G,B triple, got '{raw}'"));
    }
    let r = parts[0]
        .parse::<u8>()
        .map_err(|e| format!("invalid red channel '{}': {e}", parts[0]))?;
    let g = parts[1]
        .parse::<u8>()
        .map_err(|e| format!("invalid green channel '{}': {e}", parts[1]))?;
    let b = parts[2]
        .parse::<u8>()
        .map_err(|e| format!("invalid blue channel '{}': {e}", parts[2]))?;
    Ok([r, g, b])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oklab_roundtrip_is_accurate() {
        for sample in [[9, 9, 29], [251, 84, 43], [32, 82, 62], [248, 233, 228]] {
            let lab = rgb_to_oklab([sample[0] as f64, sample[1] as f64, sample[2] as f64]);
            let back = oklab_to_rgb(lab);
            for i in 0..3 {
                let diff = (back[i] - sample[i] as f64).abs();
                assert!(diff <= 1.0, "channel {i} drift {diff} for {sample:?}");
            }
        }
    }

    #[test]
    fn generates_twelve_stop_oklab_gradient() {
        let theme = WorkspaceTheme::default();
        let css = generate_css_gradient(&theme);
        assert!(css.starts_with("linear-gradient(-30deg, "));
        assert_eq!(css.matches("rgb(").count(), GRADIENT_STOPS);
        assert!(css.contains("0%") && css.contains("100%"));
    }

    #[test]
    fn preset_themes_all_valid() {
        let presets = preset_themes();
        assert!(presets.len() >= 5);
        for p in presets {
            assert!(!p.name.is_empty());
            assert!(!p.stops.is_empty());
        }
    }
}
