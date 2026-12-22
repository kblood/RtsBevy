//! The ground.

use crate::*;
use serde::{Deserialize, Serialize};
use std::ops::{Index, IndexMut};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ground {
    #[default]
    Land,
    /// Low ground that is under shallow water at high tide: everybody but the Brine wades (60 % speed), nothing can be built on it.
    Basin,
    /// Always water, too deep to walk; flyers cross it.
    Deep,
    /// Rock that nobody walks on. Flyers cross it.
    Rock,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub ground: Ground,
    /// 0 to 3. One can only walk between equal levels, or over ramps. A ramp's level is its LOWER end; it joins `level` and `level + 1`.
    pub level: u8,
    pub ramp: bool,
    /// No building here: ramps, near salt, narrow passes.
    pub keep_free: bool,
    /// The building or salt field that stands here. Written by `World::block` only.
    pub blocked: bool,
    /// Wet ground of the Brine. Only `brine` writes it.
    pub wet: bool,
    /// For the picture: which kind of plants, stones, wreckage. 0 is none.
    pub decor: u8,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Map {
    pub wide: u8,
    pub high: u8,
    pub cells: Vec<Cell>,
    /// Where players begin: the middle of the main building.
    pub starts: Vec<Tile>,
    /// Grows whenever walls, buildings or ramps change: ways must be found anew.
    pub changes: u32,
}
impl Map {
    pub fn new(wide: u8, high: u8) -> Map {
        Map { wide, high, cells: vec![Cell::default(); usize::from(wide) * usize::from(high)], ..Map::default() }
    }
    pub fn nr(&self, t: Tile) -> usize {
        usize::from(t.y) * usize::from(self.wide) + usize::from(t.x)
    }
    pub fn tile(&self, nr: usize) -> Tile {
        let wide = usize::from(self.wide).max(1);
        Tile::new((nr % wide) as u8, (nr / wide) as u8)
    }
    /// `None` outside the map.
    pub fn at(&self, x: i32, y: i32) -> Option<Tile> {
        (x >= 0 && y >= 0 && x < i32::from(self.wide) && y < i32::from(self.high)).then(|| Tile::new(x as u8, y as u8))
    }
    pub fn holds(&self, t: Tile) -> bool {
        t.x < self.wide && t.y < self.high
    }
    pub fn get(&self, t: Tile) -> Option<&Cell> {
        self.holds(t).then(|| &self.cells[self.nr(t)])
    }
    pub fn tiles(&self) -> impl Iterator<Item = Tile> + use<> {
        let (wide, high) = (self.wide, self.high);
        (0..high).flat_map(move |y| (0..wide).map(move |x| Tile::new(x, y)))
    }
    pub fn walkable(&self, t: Tile) -> bool {
        self.open_to(t, Moves::Foot)
    }
    /// May such a one stand there?
    pub fn open_to(&self, t: Tile, m: Moves) -> bool {
        self.get(t).is_some_and(|c| match (m, c.ground) {
            (Moves::Flies, _) => true,
            (_, Ground::Rock) => false,
            (_, Ground::Deep) => m == Moves::Swims && !c.blocked,
            _ => !c.blocked,
        })
    }
    /// Can one on foot go from `a` to `b`, which share a side or a corner? Corners are never cut.
    pub fn joined(&self, a: Tile, b: Tile) -> bool {
        self.joined_for(a, b, Moves::Foot)
    }
    pub fn joined_for(&self, a: Tile, b: Tile, m: Moves) -> bool {
        if m == Moves::Flies {
            return self.holds(a) && self.holds(b);
        }
        if !self.open_to(a, m) || !self.open_to(b, m) {
            return false;
        }
        if a.x != b.x && a.y != b.y {
            let (c, d) = (Tile::new(a.x, b.y), Tile::new(b.x, a.y));
            return [(a, c), (c, b), (a, d), (d, b)].into_iter().all(|(p, q)| self.joined_for(p, q, m));
        }
        let (p, q) = (self[a], self[b]);
        let (low, high) = if p.level <= q.level { (p, q) } else { (q, p) };
        // Deep water lies beside the shore of the lowest level.
        low.level == high.level || m == Moves::Climbs || (low.ramp && high.level == low.level + 1)
    }
}
/// Panics outside the map: use tiles that came from the map, or [`Map::get`].
impl Index<Tile> for Map {
    type Output = Cell;
    fn index(&self, t: Tile) -> &Cell {
        &self.cells[self.nr(t)]
    }
}
impl IndexMut<Tile> for Map {
    fn index_mut(&mut self, t: Tile) -> &mut Cell {
        let nr = self.nr(t);
        &mut self.cells[nr]
    }
}

/// Which tiles a building of this size with this middle covers. Odd sizes: `at` is the middle tile; even ones: the tile right below the middle.
pub fn footprint(at: Tile, size: (u8, u8)) -> impl Iterator<Item = (i32, i32)> {
    let (x0, y0) = (i32::from(at.x) - i32::from(size.0) / 2, i32::from(at.y) - i32::from(size.1) / 2);
    (0..i32::from(size.1)).flat_map(move |y| (0..i32::from(size.0)).map(move |x| (x0 + x, y0 + y)))
}
/// The true middle of a building.
pub fn middle_of(at: Tile, size: (u8, u8)) -> Pos {
    let mid = |t: u8, n: u8| (i32::from(t) - i32::from(n) / 2) * ONE + i32::from(n) * ONE / 2;
    Pos { x: mid(at.x, size.0), y: mid(at.y, size.1) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Good {
    Salt,
    Glow,
}

/// A salt crystal (1 tile, blocks it) or a vent (2x2, free until something is built on it).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Field {
    pub good: Good,
    pub at: Tile,
    pub left: i32,
    /// At the start; for the size of the picture.
    pub full: i32,
    /// The pump, bloom or still on the vent, or the reef on this salt.
    pub used_by: Option<UnitId>,
}
impl Field {
    pub fn size(&self) -> (u8, u8) {
        if self.good == Good::Salt { (1, 1) } else { (2, 2) }
    }
    pub fn middle(&self) -> Pos {
        middle_of(self.at, self.size())
    }
}
