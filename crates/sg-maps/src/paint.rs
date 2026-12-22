//! The brush for maps: everything painted once appears for every player, so that nobody has the better ground.

use crate::{decor, home::Home};
use sg_contract::*;

/// A map looks the same after half a turn (two players), or after each quarter (four).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turns {
    None,
    Half,
    Quarter,
}
#[derive(Clone, Copy, Debug)]
pub enum Paint {
    Land(u8),
    Basin,
    Deep,
    /// Keeps the height of the ground it stands on.
    Rock,
    /// The same ground, but no building may stand here.
    Free,
}
/// Side of a main building where its salt lies; also the way up a ramp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    N,
    Ne,
    E,
    Se,
    S,
    Sw,
    W,
    Nw,
}
/// Salt round a main building whose middle is (0, 0), for a building with its back to the west and to the north-west; the others are these,
/// turned. All lie 6 to 7 tiles from the middle, with gaps for reefs and mirrors.
const WEST: [(i32, i32); 8] = [(-7, -1), (-7, 1), (-7, -2), (-6, 3), (-6, -4), (-5, 4), (-5, -5), (-7, 2)];
const WEST_VENT: (i32, i32) = (-1, -7);
const NORTH_WEST: [(i32, i32); 8] = [(-6, -4), (-5, -5), (-4, -6), (-7, -2), (-2, -7), (-7, -1), (-1, -7), (-7, 1)];
const NORTH_WEST_VENT: (i32, i32) = (3, -7);
/// Salt in a crystal at the start; glow in a vent.
pub const CRYSTAL: i32 = 1500;
pub const VENT: i32 = 5000;
/// Smaller patches of ground that nobody on foot can reach become rock.
const PATCH: usize = 14;
/// Building is not allowed this near to salt: workers need the room.
const ROOM_ROUND_SALT: i32 = 2;

pub struct Base {
    at: (i32, i32),
    back: Side,
    crystals: usize,
    salt: i32,
    vent: bool,
    start: bool,
}
pub struct Painter {
    pub map: Map,
    turns: Turns,
    seed: u64,
    bases: Vec<Base>,
    /// Loose crystals: place, salt.
    loose: Vec<((i32, i32), i32)>,
}
impl Painter {
    /// `seed` shapes the shores; it belongs to the map, not to the game.
    pub fn new(wide: u8, high: u8, turns: Turns, seed: u64) -> Painter {
        Painter { map: Map::new(wide, high), turns, seed, bases: Vec::new(), loose: Vec::new() }
    }
    /// Where a tile, or a thing whose middle lies on corners (`even`), appears; the first is itself, the second always lies opposite.
    fn images(&self, x: i32, y: i32, even: bool) -> Vec<(i32, i32)> {
        let e = i32::from(!even);
        let (w, h) = (i32::from(self.map.wide) - e, i32::from(self.map.high) - e);
        match self.turns {
            Turns::None => vec![(x, y)],
            Turns::Half => vec![(x, y), (w - x, h - y)],
            Turns::Quarter => vec![(x, y), (w - x, h - y), (w - y, x), (y, w - x)],
        }
    }
    /// -100 to 100, smooth, always the same for the same place.
    fn noise(&self, x: i32, y: i32) -> i32 {
        const WIDE: i32 = 5;
        let knot = |x: i32, y: i32| {
            let at = ((x as u64) << 32) ^ u64::from(y as u32);
            Dice::new(self.seed ^ at.wrapping_mul(0x9E37_79B9_7F4A_7C15)).between(-100, 100)
        };
        let (kx, ky) = (x.div_euclid(WIDE), y.div_euclid(WIDE));
        let (fx, fy) = (x.rem_euclid(WIDE), y.rem_euclid(WIDE));
        let row = |y: i32| knot(kx, y) * (WIDE - fx) + knot(kx + 1, y) * fx;
        (row(ky) * (WIDE - fy) + row(ky + 1) * fy) / (WIDE * WIDE)
    }
    fn put(&mut self, x: i32, y: i32, paint: Paint) {
        for (x, y) in self.images(x, y, false) {
            let Some(t) = self.map.at(x, y) else { continue };
            let c = &mut self.map[t];
            match paint {
                Paint::Land(level) => *c = Cell { level, ..Cell::default() },
                Paint::Basin => *c = Cell { ground: Ground::Basin, ..Cell::default() },
                Paint::Deep => *c = Cell { ground: Ground::Deep, ..Cell::default() },
                Paint::Rock => *c = Cell { ground: Ground::Rock, level: c.level, ..Cell::default() },
                Paint::Free => c.keep_free = true,
            }
        }
    }
    fn fill(&mut self, paint: Paint, inside: impl Fn(&Painter, i32, i32) -> bool) {
        for y in 0..i32::from(self.map.high) {
            for x in 0..i32::from(self.map.wide) {
                if inside(self, x, y) {
                    self.put(x, y, paint);
                }
            }
        }
    }
    /// Both corners belong to it.
    pub fn rect(&mut self, (x0, y0): (i32, i32), (x1, y1): (i32, i32), paint: Paint) {
        self.fill(paint, |_, x, y| (x0..=x1).contains(&x) && (y0..=y1).contains(&y));
    }
    /// Round, with a ragged edge. The middle is a corner between tiles.
    pub fn blob(&mut self, (cx, cy): (i32, i32), (rx, ry): (i32, i32), paint: Paint) {
        self.round((cx, cy), (rx, ry), 3, paint);
    }
    /// `rough`: 0 is a clean oval, 3 a natural shore.
    pub fn round(&mut self, (cx, cy): (i32, i32), (rx, ry): (i32, i32), rough: i32, paint: Paint) {
        self.fill(paint, |p, x, y| {
            let (dx, dy) = (2 * (x - cx) + 1, 2 * (y - cy) + 1);
            dx * dx * 250 / (rx * rx) + dy * dy * 250 / (ry * ry) <= 1000 + p.noise(x, y) * rough
        });
    }
    /// Along a line through these places, so many tiles to each side.
    pub fn band(&mut self, places: &[(i32, i32)], half: i32, paint: Paint) {
        self.fill(paint, |p, x, y| {
            let most = i64::from(half * 100 + p.noise(x, y) * half.min(4) / 5);
            places.windows(2).any(|l| {
                let ((ax, ay), (bx, by)) = (l[0], l[1]);
                let (dx, dy) = (i64::from(bx - ax), i64::from(by - ay));
                let (px, py) = (i64::from(x - ax), i64::from(y - ay));
                let length2 = (dx * dx + dy * dy).max(1);
                let along = (px * dx + py * dy).clamp(0, length2);
                // Hundredths of a tile from the nearest place of the line.
                let (ex, ey) = (px * 100 - dx * 100 * along / length2, py * 100 - dy * 100 * along / length2);
                ex * ex + ey * ey <= most * most
            })
        });
    }
    /// The edge of the map, about so many tiles deep.
    pub fn rim(&mut self, deep: i32, paint: Paint) {
        let (w, h) = (i32::from(self.map.wide), i32::from(self.map.high));
        self.fill(paint, |p, x, y| x.min(y).min(w - 1 - x).min(h - 1 - y) * 100 < deep * 100 + p.noise(x, y));
    }
    /// A ramp over these tiles that goes up from `low` towards `up` (N, E, S or W), with rocks at its sides and even ground at both ends.
    pub fn ramp(&mut self, (x0, y0): (i32, i32), (x1, y1): (i32, i32), up: Side, low: u8) {
        /// Tiles of rock at each side, of even ground before and behind.
        const CHEEK: i32 = 2;
        const LANDING: i32 = 4;
        let (dx, dy): (i32, i32) = match up {
            Side::N => (0, -1),
            Side::S => (0, 1),
            Side::W => (-1, 0),
            _ => (1, 0),
        };
        let (sx, sy) = (dy.abs(), dx.abs());
        self.rect((x0 - CHEEK * sx, y0 - CHEEK * sy), (x1 + CHEEK * sx, y1 + CHEEK * sy), Paint::Land(low));
        self.rect((x0 - CHEEK * sx, y0 - CHEEK * sy), (x1 + CHEEK * sx, y1 + CHEEK * sy), Paint::Rock);
        // The strips beyond both ends.
        let strip = |s: i32| {
            let (lx, ly) = (dx * s, dy * s);
            let from = (if lx > 0 { x1 + 1 } else { x0 + lx }, if ly > 0 { y1 + 1 } else { y0 + ly });
            let to = (if lx < 0 { x0 - 1 } else { x1 + lx }, if ly < 0 { y0 - 1 } else { y1 + ly });
            (from, to)
        };
        for (end, level) in [(strip(LANDING), low + 1), (strip(-LANDING), low)] {
            self.rect(end.0, end.1, Paint::Land(level));
            self.rect(end.0, end.1, Paint::Free);
        }
        self.rect((x0, y0), (x1, y1), Paint::Land(low));
        self.rect((x0, y0), (x1, y1), Paint::Free);
        for y in y0..=y1 {
            for x in x0..=x1 {
                for (x, y) in self.images(x, y, false) {
                    if let Some(t) = self.map.at(x, y) {
                        self.map[t].ramp = true;
                    }
                }
            }
        }
    }
    /// Room for a main building with salt at its `back`, on even ground of this level. The middle is a corner between tiles.
    pub fn base(&mut self, at: (i32, i32), level: u8, back: Side, crystals: usize) {
        self.round(at, (10, 10), 0, Paint::Land(level));
        self.bases.push(Base { at, back, crystals, salt: CRYSTAL, vent: true, start: false });
    }
    /// The same with 8 crystals; a player begins here, and another at each of its images.
    pub fn start(&mut self, at: (i32, i32), level: u8, back: Side) {
        self.base(at, level, back, 8);
        if let Some(b) = self.bases.last_mut() {
            b.start = true;
        }
    }
    /// So much in each crystal of the base painted last.
    pub fn salt(&mut self, salt: i32) {
        if let Some(b) = self.bases.last_mut() {
            b.salt = salt;
        }
    }
    /// One crystal alone, or a vent on its own.
    pub fn crystal(&mut self, at: (i32, i32), salt: i32) {
        self.loose.push((at, salt));
    }
    /// Ground, salt and vents are done: a world without players, and the homes of those who will come.
    pub fn finish(mut self) -> (World, Vec<Home>) {
        self.close_patches();
        self.strew();
        let mut w = World { map: std::mem::take(&mut self.map), ..World::default() };
        let mut homes = Vec::new();
        // `images` needs the size.
        let (wide, high) = (w.map.wide, w.map.high);
        (self.map.wide, self.map.high) = (wide, high);
        // The first bases are those of the players: their fields come first in the table.
        self.bases.sort_by_key(|b| !b.start);
        for b in &self.bases {
            let (table, vent) = b.table();
            let place = |(dx, dy): (i32, i32), even: bool| self.images(b.at.0 + dx, b.at.1 + dy, even);
            for (i, middle) in self.images(b.at.0, b.at.1, true).into_iter().enumerate() {
                let mut salt = Vec::new();
                for d in table.iter().take(b.crystals) {
                    salt.extend(place(*d, false).get(i).and_then(|t| field(&mut w, Good::Salt, *t, b.salt)));
                }
                if b.vent {
                    place(vent, true).get(i).and_then(|t| field(&mut w, Good::Glow, *t, VENT));
                }
                let Some(at) = w.map.at(middle.0, middle.1) else { continue };
                if b.start {
                    w.map.starts.push(at);
                    homes.push(Home { at, salt });
                }
            }
        }
        for (at, salt) in &self.loose {
            for t in self.images(at.0, at.1, false) {
                field(&mut w, Good::Salt, t, *salt);
            }
        }
        keep_free(&mut w);
        (w, homes)
    }
    /// Ground nobody on foot can reach is rock when it is small. Larger patches are meant: landings from the sea.
    fn close_patches(&mut self) {
        let mut seen = vec![false; self.map.cells.len()];
        for t in self.map.tiles() {
            if seen[self.map.nr(t)] || !self.map.walkable(t) {
                continue;
            }
            seen[self.map.nr(t)] = true;
            let mut patch = vec![t];
            let mut next = 0;
            while let Some(a) = patch.get(next).copied() {
                next += 1;
                for b in sides(&self.map, a) {
                    if !seen[self.map.nr(b)] && self.map.joined(a, b) {
                        seen[self.map.nr(b)] = true;
                        patch.push(b);
                    }
                }
            }
            if patch.len() < PATCH {
                for t in patch {
                    self.map[t].ground = Ground::Rock;
                }
            }
        }
    }
    /// Plants, stones and wreckage, in drifts, never on ways or where a base will stand.
    fn strew(&mut self) {
        for t in self.map.tiles() {
            let (x, y) = (i32::from(t.x), i32::from(t.y));
            let images: Vec<Tile> = self.images(x, y, false).into_iter().filter_map(|(x, y)| self.map.at(x, y)).collect();
            if images.iter().any(|i| *i < t) || self.map[t].keep_free {
                continue;
            }
            let c = self.map[t];
            let near = |ground: Ground| sides(&self.map, t).any(|n| self.map[n].ground == ground);
            let mut dice = Dice::new(self.seed ^ (u64::from(t.x) << 40) ^ (u64::from(t.y) << 20));
            // Thick here, empty there.
            let thick = (self.noise(x + 300, y + 700) + 60).max(0) as u32;
            let kinds: &[u8] = match c.ground {
                Ground::Rock if near(Ground::Land) => &[decor::NONE],
                Ground::Rock => &[decor::NEEDLE, decor::NEEDLE, decor::HULL],
                Ground::Deep => &[decor::KELP],
                Ground::Basin => &[decor::SHELLS, decor::CORAL, decor::CORAL, decor::KELP, decor::CRUST],
                Ground::Land if near(Ground::Basin) || near(Ground::Deep) => &[decor::SHELLS, decor::DRIFTWOOD, decor::STONES],
                Ground::Land if c.level > 0 => &[decor::GRASS, decor::GRASS, decor::STONES, decor::SCRAP, decor::SHARDS],
                Ground::Land => &[decor::GRASS, decor::GRASS, decor::STONES, decor::STONES, decor::SCRAP, decor::CRUST],
            };
            let base =
                self.bases.iter().any(|b| images.iter().any(|i| (i32::from(i.x) - b.at.0).abs().max((i32::from(i.y) - b.at.1).abs()) < 8));
            if !base && dice.chance(if c.ground == Ground::Rock { 60 } else { thick }) {
                let kind = dice.pick(kinds).copied().unwrap_or(decor::NONE);
                for i in images {
                    self.map[i].decor = kind;
                }
            }
        }
    }
}
impl Base {
    /// Places of the salt and of the vent from the middle.
    fn table(&self) -> (Vec<(i32, i32)>, (i32, i32)) {
        let (salt, vent, quarters) = match self.back {
            Side::W => (WEST, WEST_VENT, 0),
            Side::N => (WEST, WEST_VENT, 1),
            Side::E => (WEST, WEST_VENT, 2),
            Side::S => (WEST, WEST_VENT, 3),
            Side::Nw => (NORTH_WEST, NORTH_WEST_VENT, 0),
            Side::Ne => (NORTH_WEST, NORTH_WEST_VENT, 1),
            Side::Se => (NORTH_WEST, NORTH_WEST_VENT, 2),
            Side::Sw => (NORTH_WEST, NORTH_WEST_VENT, 3),
        };
        // A tile lies between two corners, a vent on one.
        let turn = |(x, y): (i32, i32), tile: i32| (0..quarters).fold((x, y), |(x, y), _| (-tile - y, x));
        (salt.into_iter().map(|d| turn(d, 1)).collect(), turn(vent, 0))
    }
}

/// Tiles that share a side.
pub fn sides(map: &Map, t: Tile) -> impl Iterator<Item = Tile> + use<> {
    let (x, y) = (i32::from(t.x), i32::from(t.y));
    [(0, -1), (1, 0), (0, 1), (-1, 0)].map(|(dx, dy)| map.at(x + dx, y + dy)).into_iter().flatten()
}
/// A crystal or a vent on the map, unless its place is not free.
pub fn field(w: &mut World, good: Good, (x, y): (i32, i32), much: i32) -> Option<FieldId> {
    let at = w.map.at(x, y)?;
    let f = Field { good, at, left: much, full: much, used_by: None };
    let (middle, size) = (f.middle(), f.size());
    let tiles = w.covered(middle, size);
    let ready = tiles.len() == usize::from(size.0 * size.1) && tiles.iter().all(|t| w.map.walkable(*t) && w.map[*t].ground == Ground::Land);
    if !ready {
        return None;
    }
    for t in &tiles {
        w.map[*t].decor = decor::NONE;
    }
    if good == Good::Salt {
        w.block(middle, size, true);
    }
    Some(w.fields.add(f))
}
/// No buildings near salt; but always on vents.
pub fn keep_free(w: &mut World) {
    let fields: Vec<Field> = w.fields.iter().map(|f| f.1.clone()).collect();
    for f in fields.iter().filter(|f| f.good == Good::Salt) {
        let (x, y) = (i32::from(f.at.x), i32::from(f.at.y));
        for y in y - ROOM_ROUND_SALT..=y + ROOM_ROUND_SALT {
            for x in x - ROOM_ROUND_SALT..=x + ROOM_ROUND_SALT {
                if let Some(t) = w.map.at(x, y) {
                    w.map[t].keep_free = true;
                }
            }
        }
    }
    for f in fields.iter().filter(|f| f.good == Good::Glow) {
        for t in w.covered(f.middle(), f.size()) {
            w.map[t].keep_free = false;
        }
    }
}
