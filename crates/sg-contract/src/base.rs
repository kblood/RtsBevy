//! Numbers, places, chance and tables. No floats, no hash maps: the same input gives the same game on every machine.

use serde::{Deserialize, Serialize};

/// Ticks a second. All times in the simulation are ticks.
pub const HZ: u32 = 20;
/// Parts of a tile. All lengths in the simulation are these parts.
pub const ONE: i32 = 1024;

pub const fn secs(s: u32) -> u32 {
    s * HZ
}
/// Hundredths of a tile per second as parts per tick: `speed(250)` is 2.5 tiles a second.
pub const fn speed(hundredths: i32) -> i32 {
    hundredths * ONE / (100 * HZ as i32)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Tile {
    /// East.
    pub x: u8,
    /// South. The view puts it on world z.
    pub y: u8,
}
impl Tile {
    pub const fn new(x: u8, y: u8) -> Tile {
        Tile { x, y }
    }
    pub fn middle(self) -> Pos {
        Pos { x: i32::from(self.x) * ONE + ONE / 2, y: i32::from(self.y) * ONE + ONE / 2 }
    }
    /// The length of the shortest way without walls: 10 straight, 14 across. The guess of A*.
    pub fn far(self, to: Tile) -> u32 {
        let (dx, dy) = (u32::from(self.x.abs_diff(to.x)), u32::from(self.y.abs_diff(to.y)));
        10 * dx.max(dy) + 4 * dx.min(dy)
    }
    /// Shares a side.
    pub fn touches(self, to: Tile) -> bool {
        self.x.abs_diff(to.x) + self.y.abs_diff(to.y) == 1
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pos {
    pub x: i32,
    pub y: i32,
}
impl Pos {
    pub fn tile(self) -> Tile {
        Tile { x: (self.x / ONE).clamp(0, 255) as u8, y: (self.y / ONE).clamp(0, 255) as u8 }
    }
    pub fn dist2(self, to: Pos) -> i64 {
        let (dx, dy) = (i64::from(to.x - self.x), i64::from(to.y - self.y));
        dx * dx + dy * dy
    }
    pub fn dist(self, to: Pos) -> i32 {
        self.dist2(to).isqrt() as i32
    }
    /// One step of at most `step` parts towards `to`.
    pub fn toward(self, to: Pos, step: i32) -> Pos {
        let d = self.dist(to);
        if d <= step {
            return to;
        }
        let go = |a: i32, b: i32| a + (i64::from(b - a) * i64::from(step) / i64::from(d)) as i32;
        Pos { x: go(self.x, to.x), y: go(self.y, to.y) }
    }
}

macro_rules! ids {
    ($($(#[$doc:meta])* $name:ident),+ $(,)?) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        pub struct $name(pub u32);
        impl From<u32> for $name {
            fn from(n: u32) -> Self {
                $name(n)
            }
        }
    )+};
}
ids!(UnitId, FieldId, WreckId, ShotId, ZoneId);

/// Rows in the order they came, with numbers that are never used again. A dead id finds nothing.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Table<K, T> {
    last: u32,
    rows: Vec<(K, T)>,
}
impl<K, T> Default for Table<K, T> {
    fn default() -> Self {
        Table { last: 0, rows: Vec::new() }
    }
}
impl<K: Copy + Ord + From<u32>, T> Table<K, T> {
    pub fn add(&mut self, row: T) -> K {
        self.last += 1;
        let id = K::from(self.last);
        self.rows.push((id, row));
        id
    }
    fn place(&self, id: K) -> Option<usize> {
        self.rows.binary_search_by_key(&id, |r| r.0).ok()
    }
    pub fn get(&self, id: K) -> Option<&T> {
        self.place(id).map(|i| &self.rows[i].1)
    }
    pub fn get_mut(&mut self, id: K) -> Option<&mut T> {
        self.place(id).map(|i| &mut self.rows[i].1)
    }
    pub fn iter(&self) -> impl Iterator<Item = (K, &T)> {
        self.rows.iter().map(|r| (r.0, &r.1))
    }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (K, &mut T)> {
        self.rows.iter_mut().map(|r| (r.0, &mut r.1))
    }
    /// For loops that must change the world on the way: `for id in w.units.ids() { ... }`.
    pub fn ids(&self) -> Vec<K> {
        self.rows.iter().map(|r| r.0).collect()
    }
    /// Only [`crate::World::end`] removes rows, at the end of a tick (see `gone`).
    pub fn retain(&mut self, mut keep: impl FnMut(K, &T) -> bool) {
        self.rows.retain(|r| keep(r.0, &r.1));
    }
    pub fn len(&self) -> usize {
        self.rows.len()
    }
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Whose chance it is. Each system has its own, so that one more roll in one of them changes nothing in the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stream {
    Map = 1,
    Walk,
    Fight,
    Base,
    Harvest,
    Rig,
    Brine,
    Vit,
    Sight,
    Mind,
    Level,
}

/// SplitMix64. Made anew where it is needed: `w.dice(Stream::Fight, id.0)`. Nobody keeps one.
#[derive(Clone, Copy, Debug)]
pub struct Dice(u64);
impl Dice {
    pub fn new(seed: u64) -> Dice {
        Dice(seed)
    }
    pub fn at(seed: u64, tick: u32, stream: Stream, who: u32) -> Dice {
        let mut d = Dice(seed ^ ((u64::from(tick) << 32) | u64::from(who)).wrapping_mul(0xD6E8_FEB8_6659_FD93));
        d.0 = d.roll() ^ (stream as u64);
        d.roll();
        d
    }
    pub fn roll(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// 0 up to, but not including, `n`.
    pub fn below(&mut self, n: u32) -> u32 {
        (((self.roll() >> 32) * u64::from(n)) >> 32) as u32
    }
    /// Both ends included.
    pub fn between(&mut self, low: i32, high: i32) -> i32 {
        low + self.below((high - low + 1).max(1) as u32) as i32
    }
    /// True `n` times in a thousand.
    pub fn chance(&mut self, n: u32) -> bool {
        self.below(1000) < n
    }
    pub fn pick<'a, T>(&mut self, of: &'a [T]) -> Option<&'a T> {
        if of.is_empty() { None } else { of.get(self.below(of.len() as u32) as usize) }
    }
}
