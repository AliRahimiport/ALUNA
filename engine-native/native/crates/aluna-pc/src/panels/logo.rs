//! ALUNA's logo for the F10 and F9 panels: premultiplied RGBA, 240x78.
const WIDTH: u32 = 240;
const HEIGHT: u32 = 78;
static RGBA: &[u8] = include_bytes!("aluna_logo.rgba");

/// How wide the logo is when it is this high.
pub(super) fn width(height: u32) -> u32 {
    height * WIDTH / HEIGHT
}

/// Gives `put` every texel of the logo scaled to `height`: where it is, its premultiplied colour and how much it covers.
pub(super) fn each(height: u32, mut put: impl FnMut(u32, u32, [u8; 3], u8)) {
    let width = width(height);
    for y in 0..height {
        for x in 0..width {
            // The mean of four samples, so that the small logo stays smooth.
            let mut sum = [0u32; 4];
            for (dx, dy) in [(1, 1), (3, 1), (1, 3), (3, 3)] {
                let sx = ((x * 4 + dx) * WIDTH / (width * 4)).min(WIDTH - 1);
                let sy = ((y * 4 + dy) * HEIGHT / (height * 4)).min(HEIGHT - 1);
                let at = ((sy * WIDTH + sx) * 4) as usize;
                sum.iter_mut().zip(&RGBA[at..at + 4]).for_each(|(s, &c)| *s += u32::from(c));
            }
            let [r, g, b, a] = sum.map(|s| (s / 4) as u8);
            if a > 0 {
                put(x, y, [r, g, b], a);
            }
        }
    }
}
