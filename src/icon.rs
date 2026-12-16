use tao::window::Icon;

/// Build a 32x32 RGBA Zen concentric-ring emblem icon for the Windows taskbar and window.
pub fn build_zen_icon() -> Option<Icon> {
    const SIZE: usize = 32;
    let mut rgba = vec![0u8; SIZE * SIZE * 4];
    let cx = (SIZE as f32 - 1.0) / 2.0;
    let cy = (SIZE as f32 - 1.0) / 2.0;

    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let idx = (y * SIZE + x) * 4;

            // Smooth outer disk alpha (#101014 midnight canvas)
            let bg_alpha = (15.2 - dist).clamp(0.0, 1.0);
            if bg_alpha <= 0.0 {
                continue;
            }

            let mut r = 16.0_f32;
            let mut g = 16.0_f32;
            let mut b = 22.0_f32;

            // Subtle coral outer Zen halo ring (#f76f53) around radius 11.4
            let coral_ring = (1.0 - (dist - 11.4).abs() / 1.45).clamp(0.0, 1.0);
            r = r * (1.0 - coral_ring) + 247.0 * coral_ring;
            g = g * (1.0 - coral_ring) + 111.0 * coral_ring;
            b = b * (1.0 - coral_ring) + 83.0 * coral_ring;

            // Crisp ivory inner Zen ring (#f7f3ee) around radius 7.1
            let mid_ring = (1.0 - (dist - 7.1).abs() / 1.25).clamp(0.0, 1.0);
            r = r * (1.0 - mid_ring) + 247.0 * mid_ring;
            g = g * (1.0 - mid_ring) + 243.0 * mid_ring;
            b = b * (1.0 - mid_ring) + 238.0 * mid_ring;

            // Ivory center core dot (#f7f3ee) inside radius 2.5
            let core = (2.8 - dist).clamp(0.0, 1.0);
            r = r * (1.0 - core) + 247.0 * core;
            g = g * (1.0 - core) + 243.0 * core;
            b = b * (1.0 - core) + 238.0 * core;

            rgba[idx] = r.round().clamp(0.0, 255.0) as u8;
            rgba[idx + 1] = g.round().clamp(0.0, 255.0) as u8;
            rgba[idx + 2] = b.round().clamp(0.0, 255.0) as u8;
            rgba[idx + 3] = (bg_alpha * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }

    Icon::from_rgba(rgba, SIZE as u32, SIZE as u32).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_32x32_rgba_icon() {
        assert!(build_zen_icon().is_some());
    }
}
