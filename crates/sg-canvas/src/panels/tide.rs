//! In the middle above: a window on the sea. The water stands as high in it as out there, the moon climbs until the sea turns.

use crate::{Area, Ink, Sheet, Tip, skin};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TideClock {
    pub high: bool,
    /// Water, 0 out to 1000 in.
    pub level: i32,
    /// Thousandths of this tide that are over.
    pub share: i32,
    pub seconds: u32,
    pub word: String,
    /// The sea comes in a few seconds, and this is the bright half of a beat.
    pub alarm: bool,
    pub beat: bool,
    pub tip: Tip,
}
const W: i32 = 150;
const H: i32 = 38;

impl TideClock {
    pub fn draw<A>(&self, s: &mut Sheet<A>) {
        s.begin(W, H);
        let (all, look) = (s.canvas.whole(), s.skin);
        skin::board(&mut s.canvas, all, look);
        let a = Area::new(skin::EDGE - 1, skin::EDGE - 1, W - 2 * skin::EDGE + 2, H - 2 * skin::EDGE + 2);
        let c = &mut s.canvas;
        c.within = Some(a);
        for y in 0..a.h {
            let sky: Ink = skin::mix([24, 26, 62, 255], [150, 84, 104, 255], y * y, a.h * a.h);
            c.rect(Area::new(a.x, a.y + y, a.w, 1), sky);
        }
        for (x, y) in [(9, 3), (24, 9), (43, 4), (61, 11), (78, 3), (97, 8), (118, 4), (131, 12)] {
            c.dot(a.x + x, a.y + y, [220, 216, 240, 200]);
        }
        // The moon: up while the sea is out, down again while it is in. It stands highest when the sea turns.
        let up = if self.high { 1000 - self.share } else { self.share };
        let (mx, my) = (a.x + a.w * (100 + up * 8 / 10) / 1000 / 2 + 2, a.y + a.h - 3 - (a.h - 13) * up / 1000);
        let r = 8;
        for j in -r - 3i32..=r + 3 {
            for i in -r - 3i32..=r + 3 {
                let d = i * i + j * j;
                let dot: Ink = if d <= r * r {
                    let crater = (i - 2).pow(2) + (j + 3).pow(2) <= 4 || (i + 4).pow(2) + (j - 2).pow(2) <= 3;
                    skin::shade([252, 244, 214, 255], if crater { -34 } else { 0 } - (i + j).max(0) * 4)
                } else if d <= (r + 3) * (r + 3) {
                    [255, 240, 200, 50]
                } else {
                    continue;
                };
                c.dot(mx + i, my + j, dot);
            }
        }
        // The sea with its foam; the line where it will stand when it is in.
        let full = a.h - 7;
        let deep = 3 + (full - 3) * self.level.clamp(0, 1000) / 1000;
        for x in 0..a.w {
            let wave = ((x as f32) * 0.32 + self.share as f32 * 0.02).sin();
            let top = a.y + a.h - deep + (wave * 1.3).round() as i32;
            c.rect(Area::new(a.x + x, top, 1, a.h), [34, 150, 168, 232]);
            c.rect(Area::new(a.x + x, top + 5, 1, a.h), [22, 96, 138, 200]);
            c.dot(a.x + x, top, [226, 255, 248, 255]);
            if !self.high && x % 5 < 2 {
                c.dot(a.x + x, a.y + a.h - full, [150, 236, 240, 170]);
            }
        }
        let ink = match () {
            _ if self.alarm && self.beat => [255, 246, 150, 255],
            _ if self.high => [190, 255, 246, 255],
            _ => [255, 250, 236, 255],
        };
        let right = a.x + a.w - 4;
        c.edged_right(right, a.y + 2, &self.seconds.to_string(), 2, ink);
        c.edged_right(right, a.y + 17, &self.word, 1, ink);
        // How long still, as a line under the window.
        c.rect(Area::new(a.x, a.y + a.h - 1, a.w * self.share.clamp(0, 1000) / 1000, 1), ink);
        c.within = None;
        if self.alarm && self.beat {
            for k in 0..3 {
                c.frame(Area::new(k, k, W - 2 * k, H - 2 * k), [150, 255, 246, 255]);
            }
        }
        s.hit(all, None, None, self.tip.clone());
    }
}
