//! One who looks: how far, and from how high.

use sg_contract::*;

/// Tiles, whatever `Kind::sight` says, for the blinded and for building sites.
const BLIND: i32 = 2;
const SITE: i32 = 4;
/// Further than this nobody sees: keeps the squares small.
const MOST: i32 = 40;
/// Sees over every edge.
const ALOFT: u8 = u8::MAX;

#[derive(Clone, Copy, Debug)]
pub struct Eye {
    at: Pos,
    /// In parts.
    far: i32,
    /// Sees ground up to this level.
    level: u8,
}
impl Eye {
    /// `None` for those inside something, and for the fallen.
    pub fn of(map: &Map, rules: &Rules, u: &Unit, now: u32) -> Option<Eye> {
        let k = rules.kind(u.kind);
        if !u.here() || k.sight <= 0 {
            return None;
        }
        let mut far = k.sight.min(MOST);
        if !u.finished() {
            far = far.min(SITE);
        }
        if u.has(Affliction::Blinded, now) {
            far = far.min(BLIND);
        }
        let level = if k.flies { ALOFT } else { height(map, u.at.tile()) };
        Some(Eye { at: u.at, far: far * ONE, level })
    }
    /// A flare hangs in the sky.
    pub fn of_flare(z: &Zone, now: u32) -> Option<Eye> {
        (z.kind == ZoneKind::Flare && z.until > now).then(|| Eye { at: z.at, far: z.radius.clamp(0, MOST * ONE), level: ALOFT })
    }
    pub fn sees(&self, map: &Map, at: Pos) -> bool {
        at.dist2(self.at) <= i64::from(self.far) * i64::from(self.far) && map.get(at.tile()).is_some_and(|c| c.level <= self.level)
    }
    /// Marks all tiles whose middle is near enough and not higher. Rock hides nothing.
    pub fn light(&self, map: &Map, tiles: &mut [u8]) {
        let wide = usize::from(map.wide);
        for y in span(self.at.y, self.far, map.high) {
            let dy = y * ONE + ONE / 2 - self.at.y;
            let half = (self.far * self.far - dy * dy).max(0).isqrt();
            let across = span(self.at.x, half, map.wide);
            if across.is_empty() {
                continue;
            }
            let row = y as usize * wide;
            let part = row + across.start as usize..row + across.end as usize;
            let (Some(cells), Some(seen)) = (map.cells.get(part.clone()), tiles.get_mut(part)) else { continue };
            if self.level == ALOFT {
                seen.fill(2);
            } else {
                for (c, t) in cells.iter().zip(seen) {
                    if c.level <= self.level {
                        *t = 2;
                    }
                }
            }
        }
    }
}

/// The tiles whose middle is within `far` of `v`, inside the map.
fn span(v: i32, far: i32, most: u8) -> std::ops::Range<i32> {
    let first = (v - far - ONE / 2 + ONE - 1).div_euclid(ONE).max(0);
    let last = (v + far - ONE / 2).div_euclid(ONE).min(i32::from(most) - 1);
    first..(last + 1).max(first)
}

/// On the last tile of a ramp one looks over the edge already; further down it is still the lower ground.
fn height(map: &Map, t: Tile) -> u8 {
    let Some(c) = map.get(t) else { return 0 };
    let over = |(dx, dy): (i32, i32)| {
        let next = map.at(i32::from(t.x) + dx, i32::from(t.y) + dy).and_then(|n| map.get(n));
        next.is_some_and(|n| n.level == c.level + 1)
    };
    c.level + u8::from(c.ramp && [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().any(over))
}
