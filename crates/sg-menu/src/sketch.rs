//! A level as seen from very far above: levels of the ground, basins, sea, salt and glow, and who begins where.

use crate::look;
use sg_canvas::{Area, Canvas, Ink, width};
use sg_contract::{Good, Ground, ONE, World};

#[derive(Clone, Copy, Debug, Default)]
struct Spot {
    ground: Ground,
    level: u8,
    ramp: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Sketch {
    pub wide: i32,
    pub high: i32,
    spots: Vec<Spot>,
    /// In tiles; a main building's middle lies on a corner.
    pub starts: Vec<(f32, f32)>,
    /// Place, and whether it is glow.
    fields: Vec<(f32, f32, bool)>,
}

impl Sketch {
    pub fn of(w: &World) -> Sketch {
        Sketch {
            wide: i32::from(w.map.wide),
            high: i32::from(w.map.high),
            spots: w.map.cells.iter().map(|c| Spot { ground: c.ground, level: c.level, ramp: c.ramp }).collect(),
            starts: w.map.starts.iter().map(|t| (f32::from(t.x), f32::from(t.y))).collect(),
            fields: w
                .fields
                .iter()
                .map(|(_, f)| {
                    let at = f.middle();
                    (at.x as f32 / ONE as f32, at.y as f32 / ONE as f32, f.good == Good::Glow)
                })
                .collect(),
        }
    }
    fn spot(&self, x: i32, y: i32) -> Option<Spot> {
        if x < 0 || y < 0 || x >= self.wide { None } else { self.spots.get((y * self.wide + x) as usize).copied() }
    }

    /// As large as fits into the area. `owners`: the number of the player at each start, if somebody begins there.
    pub fn draw(&self, c: &mut Canvas, a: Area, owners: &[Option<usize>]) {
        if self.wide == 0 || self.high == 0 {
            return;
        }
        let k = (a.w as f32 / self.wide as f32).min(a.h as f32 / self.high as f32);
        let (w, h) = ((self.wide as f32 * k) as i32, (self.high as f32 * k) as i32);
        let (left, top) = (a.x + (a.w - w) / 2, a.y + (a.h - h) / 2);
        for j in 0..h {
            for i in 0..w {
                let (x, y) = ((i as f32 / k) as i32, (j as f32 / k) as i32);
                let Some(s) = self.spot(x, y) else { continue };
                let rough = look::grain(i, j, 3) / 40 - 3 + look::grain(i / 3, j / 3, 8) / 36 - 3;
                let mut ink: Ink = match s.ground {
                    Ground::Land => [[196, 164, 126, 255], [222, 196, 156, 255], [240, 222, 190, 255], [250, 240, 220, 255]]
                        [usize::from(s.level.min(3))],
                    Ground::Basin => [122, 142, 138, 255],
                    Ground::Deep => [30, 74, 104, 255],
                    Ground::Rock => [104, 90, 106, 255],
                };
                if s.ramp {
                    ink = if (x + y) % 2 == 0 { [230, 206, 166, 255] } else { [206, 178, 138, 255] };
                }
                if s.ground == Ground::Deep && (i + 2 * j + 3 * look::grain(i / 9, j / 4, 2) / 64) % 11 == 0 {
                    ink = look::shade(ink, 14);
                }
                // Light from the upper left: high ground throws a shadow to the right and below, its lit edge is bright.
                let height = |s: Spot| match s.ground {
                    Ground::Deep => -1,
                    Ground::Rock => i32::from(s.level) + 1,
                    _ => i32::from(s.level),
                };
                let here = height(s);
                let behind = self.spot(((i - 1) as f32 / k) as i32, ((j - 1) as f32 / k) as i32).map_or(here, height);
                let ahead = self.spot(((i + 1) as f32 / k) as i32, ((j + 1) as f32 / k) as i32).map_or(here, height);
                let step = if s.ramp {
                    0
                } else if behind > here {
                    -46
                } else if behind < here {
                    22
                } else if ahead < here {
                    -20
                } else {
                    0
                };
                c.dot(left + i, top + j, look::shade(ink, rough + step));
            }
        }
        let place = |x: f32, y: f32| (left + (x * k) as i32, top + (y * k) as i32);
        for (x, y, glow) in &self.fields {
            let (px, py) = place(*x, *y);
            if *glow {
                c.rect(Area::new(px - 2, py - 1, 5, 3), [12, 60, 66, 255]);
                c.rect(Area::new(px - 1, py - 2, 3, 5), [12, 60, 66, 255]);
                c.rect(Area::new(px - 1, py - 1, 3, 3), look::GLOW);
            } else {
                c.rect(Area::new(px, py, 2, 2), [150, 60, 90, 255]);
                c.dot(px, py, [255, 214, 224, 255]);
            }
        }
        for (i, (x, y)) in self.starts.iter().enumerate() {
            let owner = owners.get(i).copied().flatten();
            let (px, py) = place(*x, *y);
            let ink = owner.map_or(look::QUIET, |p| look::PLAYERS[p % 4]);
            for (r, ink) in [(7i32, [10, 12, 20, 255]), (6, ink), (4, look::shade(ink, -70))] {
                for dy in -r..=r {
                    let half = ((r * r + r - dy * dy) as f32).sqrt() as i32;
                    c.rect(Area::new(px - half, py + dy, 2 * half + 1, 1), ink);
                }
            }
            if let Some(p) = owner {
                let text = (p + 1).to_string();
                c.text(px - width(&text) / 2, py - 3, &text, 1, [255, 255, 255, 255]);
            }
        }
        c.frame(Area::new(left - 1, top - 1, w + 2, h + 2), look::SAND_DARK);
    }
}
