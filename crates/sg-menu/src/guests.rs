//! Those who stand on the shore of the start screen.

use crate::portraits;
use sg_canvas::Canvas;

/// Who has come down to the shore: two of each people. Where the feet stand, as parts of the picture, and whether it shines.
const GUESTS: [(&str, f32, f32, bool); 6] = [
    ("bulwark", 0.755, 0.79, false),
    ("kettle", 0.405, 0.80, false),
    ("aurora", 0.90, 0.81, true),
    ("snapper", 0.64, 0.95, false),
    ("bosun", 0.475, 0.955, false),
    ("viridian", 0.815, 0.965, true),
];
#[derive(Clone, Debug, Default)]
pub struct Guest {
    /// Places in the picture that lie in the shadow.
    shadow: Vec<u32>,
    solid: Vec<(u32, [u8; 3])>,
    shine: Vec<(u32, [u8; 3])>,
    /// Above this place it breathes.
    chest: u32,
}

/// Each stands on its shadow and breathes: now and then everything above the belt is one dot higher.
pub fn company(guests: &[Guest], c: &mut Canvas, now: f32) {
    for (nr, g) in guests.iter().enumerate() {
        for at in &g.shadow {
            let at = *at as usize * 4;
            c.dots[at..at + 3].iter_mut().for_each(|v| *v = (u32::from(*v) * 6 / 10) as u8);
        }
        for (at, light) in &g.shine {
            let at = *at as usize * 4;
            (0..3).for_each(|k| c.dots[at + k] = c.dots[at + k].saturating_add(light[k]));
        }
        for (at, ink) in &g.solid {
            c.dots[*at as usize * 4..*at as usize * 4 + 3].copy_from_slice(ink);
        }
        if (now * (1.3 + 0.17 * nr as f32) + nr as f32 * 1.9).sin() > 0.25 {
            for (at, ink) in g.solid.iter().take_while(|d| d.0 < g.chest) {
                if let Some(up) = (*at as usize).checked_sub(c.width) {
                    c.dots[up * 4..up * 4 + 3].copy_from_slice(ink);
                }
            }
        }
    }
}
/// For a picture of this size.
pub fn invite(w: i32, h: i32) -> Vec<Guest> {
    let mut all = vec![];
    let place = |x: i32, y: i32| (x >= 0 && y >= 0 && x < w && y < h).then(|| (y * w + x) as u32);
    // On a narrow picture the buttons need the left half.
    for (key, x, y, shines) in GUESTS {
        let Some(f) = portraits::figure(key, shines) else { continue };
        let (x0, y0) = ((x * w as f32) as i32 - 36, (y * h as f32) as i32 - f.foot);
        if x0 < w * 32 / 100 {
            continue;
        }
        let mut g = Guest { chest: ((y0 + f.foot * 6 / 10).max(0) * w) as u32, ..Guest::default() };
        let (mid, half) = (x0 + (f.stand.0 + f.stand.1) / 2, (f.stand.1 - f.stand.0) / 2 + 7);
        for j in -5..=5 {
            for i in -half..=half {
                if (i as f32 / half as f32).powi(2) + (j as f32 / 5.5).powi(2) < 1.0 {
                    g.shadow.extend(place(mid + i, y0 + f.foot + j));
                }
            }
        }
        g.solid.extend(f.solid.iter().filter_map(|(x, y, ink)| Some((place(x0 + x, y0 + y)?, *ink))));
        g.shine.extend(f.shine.iter().filter_map(|(x, y, ink)| Some((place(x0 + x, y0 + y)?, *ink))));
        all.push(g);
    }
    all
}
