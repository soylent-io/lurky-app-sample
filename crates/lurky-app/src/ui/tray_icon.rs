//! Tray icon artwork: an eye in a disc.

/// Brand blue; macOS ignores it and tints the icon to match the menu bar.
const COLOR: [u8; 3] = [0x4a, 0x6c, 0xd4];

/// RGBA pixels, `size` square, anti-aliased. The eye is cut out of the disc,
/// the pupil is solid.
pub fn rgba(size: u32) -> Vec<u8> {
    let [r, g, b] = COLOR;
    let s = f64::from(size);
    let center = s / 2.0;
    // Coverage of a shape at signed distance `d` (pixels, negative inside).
    let cover = |d: f64| (0.5 - d).clamp(0.0, 1.0);
    let (eye_half_width, eye_half_height, pupil) = (s * 0.32, s * 0.17, s * 0.11);

    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let (px, py) = (f64::from(x) + 0.5 - center, f64::from(y) + 0.5 - center);
            let radius = px.hypot(py);
            let disc = cover(radius - (center - 1.0));
            // Approximate ellipse distance; exact enough at icon sizes.
            let in_eye =
                cover(((px / eye_half_width).hypot(py / eye_half_height) - 1.0) * eye_half_height);
            let in_pupil = cover(radius - pupil);
            let alpha = disc * (1.0 - in_eye * (1.0 - in_pupil));
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            rgba.extend([r, g, b, (alpha * 255.0).round() as u8]);
        }
    }
    rgba
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alpha(rgba: &[u8], size: u32, x: u32, y: u32) -> u8 {
        rgba[((y * size + x) * 4 + 3) as usize]
    }

    #[test]
    fn is_a_disc_with_an_eye() {
        let size = 32;
        let rgba = rgba(size);
        assert_eq!(rgba.len(), (size * size * 4) as usize);
        assert_eq!(rgba[..3], COLOR);
        assert_eq!(alpha(&rgba, size, 0, 0), 0, "corner outside the disc");
        assert_eq!(alpha(&rgba, size, 16, 3), 255, "disc above the eye");
        assert_eq!(alpha(&rgba, size, 8, 16), 0, "eye cut-out");
        assert_eq!(alpha(&rgba, size, 16, 16), 255, "pupil");
    }
}
