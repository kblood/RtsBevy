//! Which tile leads to which, and the fields of ways. All of it follows from the map alone, so it is kept beside the world and never saved.

use sg_contract::*;
use std::sync::Mutex;

/// East, south, west, north, then the corners between them.
pub const DIRS: [(i32, i32); 8] = [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)];
/// So many fields are kept; a field of a map of 128 x 128 is 32 KB.
const SHELF: usize = 200;
/// So many maps at once: the game, and tests side by side.
const MAPS: usize = 6;
/// Added for a tile beside a wall, so that ways keep off the walls where there is room.
const EDGE: u32 = 4;
pub const FAR: u16 = u16::MAX;

/// How much room a body needs. 0: any tile. 1: gaps of two tiles, also for the largest units, though they are a little wider: `shrink`
/// lets nobody squeeze through who goes for an enemy, so they would stand before the gap. 2: three tiles, for wagons of main buildings.
pub fn class_of(radius: i32) -> u8 {
    match radius {
        r if r <= ONE * 11 / 20 => 0,
        r if r <= ONE * 6 / 5 => 1,
        _ => 2,
    }
}

/// Where a field leads. `size` 0: to the tile; else to the tiles round a building with that `at` and size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub tile: Tile,
    pub size: (u8, u8),
    pub moves: Moves,
    pub class: u8,
}

/// Everything about one way to move and one size.
pub struct Net {
    wide: i32,
    high: i32,
    /// By tile, a bit for each of `DIRS`: one can go there.
    links: Vec<u8>,
    /// By tile: 0 no place to be, equal numbers are joined.
    label: Vec<u16>,
}
impl Net {
    pub fn nr(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.wide && y < self.high).then(|| (y * self.wide + x) as usize)
    }
    pub fn label(&self, t: Tile) -> u16 {
        self.nr(i32::from(t.x), i32::from(t.y)).map_or(0, |n| self.label[n])
    }
    pub fn links(&self, t: Tile) -> u8 {
        self.nr(i32::from(t.x), i32::from(t.y)).map_or(0, |n| self.links[n])
    }
    /// From a tile to itself or one of the eight round it.
    pub fn joined(&self, a: Tile, b: Tile) -> bool {
        if a == b {
            return self.label(a) != 0;
        }
        let d = (i32::from(b.x) - i32::from(a.x), i32::from(b.y) - i32::from(a.y));
        DIRS.iter().position(|x| *x == d).is_some_and(|i| self.links(a) & (1 << i) != 0)
    }
    /// The tile of this label whose middle is nearest to `to`.
    pub fn nearest(&self, label: u16, to: Pos, rings: i32) -> Option<Tile> {
        let t = to.tile();
        let mut best: Option<(i64, Tile)> = None;
        for ring in 0..=rings {
            if let Some((d, tile)) = best
                && i64::from(ring) * i64::from(ring) * i64::from(ONE) * i64::from(ONE) / 2 > d
            {
                return Some(tile);
            }
            for (x, y) in ring_of(i32::from(t.x), i32::from(t.y), ring) {
                if let Some(n) = self.nr(x, y)
                    && self.label[n] != 0
                    && (label == 0 || self.label[n] == label)
                {
                    let tile = Tile::new(x as u8, y as u8);
                    let d = tile.middle().dist2(to);
                    if best.is_none_or(|b| d < b.0) {
                        best = Some((d, tile));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }
}
/// The tiles at this distance, as a square, in a fixed order.
pub fn ring_of(x: i32, y: i32, ring: i32) -> impl Iterator<Item = (i32, i32)> {
    let row = move |dy: i32| (-ring..=ring).map(move |dx| (x + dx, y + dy));
    let sides = (1 - ring..ring).flat_map(move |dy| [(x - ring, y + dy), (x + ring, y + dy)]);
    row(-ring).chain(sides).chain(row(ring).filter(move |_| ring > 0))
}

struct Sheet {
    key: Key,
    far: Vec<u16>,
    used: u64,
}
pub struct Atlas {
    wide: i32,
    high: i32,
    codes: Vec<u8>,
    nets: [Option<Net>; 9],
    sheets: Vec<Sheet>,
    clock: u64,
}

/// What of a cell decides about ways: ground, level, ramp, blocked.
fn code(c: &Cell) -> u8 {
    let ground = match c.ground {
        Ground::Land => 0,
        Ground::Basin => 1,
        Ground::Deep => 2,
        Ground::Rock => 3,
    };
    ground | (c.level.min(3) << 2) | (u8::from(c.ramp) << 4) | (u8::from(c.blocked) << 5)
}
fn open(code: u8, m: Moves) -> bool {
    match code & 3 {
        3 => false,
        2 => m == Moves::Swims && code & 32 == 0,
        _ => code & 32 == 0,
    }
}
/// The same as `Map::joined_for` for tiles that share a side.
fn step_ok(a: u8, b: u8, m: Moves) -> bool {
    if !open(a, m) || !open(b, m) {
        return false;
    }
    let level = |c: u8| (c >> 2) & 3;
    let (low, high) = if level(a) <= level(b) { (a, b) } else { (b, a) };
    level(low) == level(high) || m == Moves::Climbs || (low & 16 != 0 && level(high) == level(low) + 1)
}

fn slot(m: Moves, class: u8) -> usize {
    let row = match m {
        Moves::Foot | Moves::Flies => 0,
        Moves::Swims => 1,
        Moves::Climbs => 2,
    };
    row * 3 + usize::from(class.min(2))
}

static KEPT: Mutex<Vec<Atlas>> = Mutex::new(Vec::new());

impl Atlas {
    /// The one for this map, from the shelf or new. Compared tile by tile, not by `Map::changes`: another world may have the same number.
    pub fn take(map: &Map) -> Atlas {
        let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
        let same = |a: &Atlas| {
            a.wide == i32::from(map.wide)
                && a.high == i32::from(map.high)
                && a.codes.len() == map.cells.len()
                && a.codes.iter().zip(&map.cells).all(|(c, cell)| *c == code(cell))
        };
        if let Some(i) = kept.iter().rposition(same) {
            return kept.remove(i);
        }
        drop(kept);
        let full = usize::from(map.wide) * usize::from(map.high) == map.cells.len();
        Atlas {
            wide: if full { i32::from(map.wide) } else { 0 },
            high: if full { i32::from(map.high) } else { 0 },
            codes: map.cells.iter().map(code).collect(),
            nets: [const { None }; 9],
            sheets: Vec::new(),
            clock: 0,
        }
    }
    pub fn give(self) {
        let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
        if kept.len() >= MAPS {
            kept.remove(0);
        }
        kept.push(self);
    }
    /// Must have been called before `net` with the same words.
    pub fn need(&mut self, m: Moves, class: u8) {
        if self.nets[slot(m, 0)].is_none() {
            self.nets[slot(m, 0)] = Some(self.draw(m));
        }
        if class > 0
            && self.nets[slot(m, class)].is_none()
            && let Some(small) = &self.nets[slot(m, 0)]
        {
            self.nets[slot(m, class)] = Some(narrow(small, class));
        }
    }
    pub fn net(&self, m: Moves, class: u8) -> Option<&Net> {
        self.nets[slot(m, class)].as_ref()
    }
    pub fn is_open(&self, t: Tile, m: Moves) -> bool {
        self.code(t).is_some_and(|c| m == Moves::Flies || open(c, m))
    }
    fn code(&self, t: Tile) -> Option<u8> {
        let (x, y) = (i32::from(t.x), i32::from(t.y));
        (x < self.wide && y < self.high).then(|| self.codes[(y * self.wide + x) as usize])
    }
    pub fn level(&self, t: Tile) -> Option<u8> {
        self.code(t).filter(|c| c & 3 < 2).map(|c| (c >> 2) & 3)
    }
    /// Up or down a cliff, where others cannot go?
    pub fn cliff(&self, a: Tile, b: Tile) -> bool {
        match (self.code(a), self.code(b)) {
            (Some(p), Some(q)) => p & 12 != q & 12 && !step_ok(p, q, Moves::Swims),
            _ => false,
        }
    }
    fn draw(&self, m: Moves) -> Net {
        let n = self.codes.len();
        let wide = self.wide as usize;
        let mut links = vec![0u8; n];
        for y in 0..self.high {
            for x in 0..self.wide {
                let i = (y * self.wide + x) as usize;
                if x + 1 < self.wide && step_ok(self.codes[i], self.codes[i + 1], m) {
                    links[i] |= 1;
                    links[i + 1] |= 4;
                }
                if y + 1 < self.high && step_ok(self.codes[i], self.codes[i + wide], m) {
                    links[i] |= 2;
                    links[i + wide] |= 8;
                }
            }
        }
        // Corners are never cut: all four sides of the square must be open.
        for y in 0..self.high - 1 {
            for x in 0..self.wide - 1 {
                let i = (y * self.wide + x) as usize;
                if links[i] & 3 == 3 && links[i + 1] & 2 != 0 && links[i + wide] & 1 != 0 {
                    links[i] |= 1 << 4;
                    links[i + wide + 1] |= 1 << 6;
                    links[i + 1] |= 1 << 5;
                    links[i + wide] |= 1 << 7;
                }
            }
        }
        let fit = self.codes.iter().map(|c| open(*c, m)).collect::<Vec<_>>();
        label(self.wide, self.high, links, &fit)
    }
    /// The first tiles of a field.
    fn seeds(&self, key: Key, net: &Net) -> Vec<usize> {
        if key.size == (0, 0) {
            return net.nr(i32::from(key.tile.x), i32::from(key.tile.y)).filter(|n| net.label[*n] != 0).into_iter().collect();
        }
        rim(net, key.tile, key.size, key.class)
    }
    /// Has the rim of this building a tile with this label?
    pub fn rim_has(&self, m: Moves, class: u8, at: Tile, size: (u8, u8), label: u16) -> bool {
        self.net(m, class).is_some_and(|net| rim(net, at, size, class).into_iter().any(|n| net.label[n] == label))
    }
    /// How far it is from each tile, 10 for a straight step; `FAR` where there is no way.
    pub fn field(&mut self, key: Key) -> usize {
        self.clock += 1;
        if let Some(i) = self.sheets.iter().position(|s| s.key == key) {
            self.sheets[i].used = self.clock;
            return i;
        }
        self.need(key.moves, key.class);
        let far = self.flood(key);
        let sheet = Sheet { key, far, used: self.clock };
        if self.sheets.len() < SHELF {
            self.sheets.push(sheet);
            return self.sheets.len() - 1;
        }
        let oldest = (0..self.sheets.len()).min_by_key(|i| self.sheets[*i].used).unwrap_or(0);
        self.sheets[oldest] = sheet;
        oldest
    }
    pub fn far(&self, field: usize) -> &[u16] {
        self.sheets.get(field).map_or(&[], |s| &s.far)
    }
    /// Dijkstra from the goal outwards, with a ring of buckets: no step costs more than 63.
    fn flood(&self, key: Key) -> Vec<u16> {
        let mut far = vec![FAR; self.codes.len()];
        let (Some(net), Some(small)) = (self.net(key.moves, key.class), self.net(key.moves, 0)) else { return far };
        let mut ring: [Vec<u32>; 64] = [const { Vec::new() }; 64];
        for n in self.seeds(key, net) {
            far[n] = 0;
            ring[0].push(n as u32);
        }
        let ahead: [i32; 8] = DIRS.map(|(x, y)| y * self.wide + x);
        let climbs = key.moves == Moves::Climbs;
        let (mut now, mut quiet) = (0u32, 0);
        while quiet < 64 {
            let mut bucket = std::mem::take(&mut ring[(now % 64) as usize]);
            quiet = if bucket.is_empty() { quiet + 1 } else { 0 };
            for n in bucket.drain(..) {
                let n = n as usize;
                if u32::from(far[n]) != now {
                    continue;
                }
                let mut links = net.links[n];
                while links != 0 {
                    let i = links.trailing_zeros() as usize;
                    links &= links - 1;
                    let m = (n as i32 + ahead[i]) as usize;
                    let mut cost = if i < 4 { 10 } else { 14 };
                    if small.links[m] != 255 {
                        cost += EDGE;
                    }
                    if climbs && !step_ok(self.codes[n], self.codes[m], Moves::Foot) {
                        cost *= 2;
                    }
                    let d = now + cost;
                    if d < u32::from(far[m]) {
                        far[m] = d as u16;
                        ring[(d % 64) as usize].push(m as u32);
                    }
                }
            }
            // The bucket goes back empty, with its memory.
            ring[(now % 64) as usize] = bucket;
            now += 1;
        }
        far
    }
}

fn rim(net: &Net, at: Tile, size: (u8, u8), class: u8) -> Vec<usize> {
    let (x0, y0) = (i32::from(at.x) - i32::from(size.0) / 2, i32::from(at.y) - i32::from(size.1) / 2);
    let (x1, y1) = (x0 + i32::from(size.0) - 1, y0 + i32::from(size.1) - 1);
    // A wagon's middle stays two tiles off.
    let off = if class == 2 { 2 } else { 1 };
    let mut found = Vec::new();
    for y in y0 - off..=y1 + off {
        for x in x0 - off..=x1 + off {
            let (dx, dy) = ((x0 - x).max(x - x1).max(0), (y0 - y).max(y - y1).max(0));
            let on = dx.max(dy) == off && (off == 2 || dx + dy == 1);
            if on
                && let Some(n) = net.nr(x, y)
                && net.label[n] != 0
            {
                found.push(n);
            }
        }
    }
    found
}

/// From the ways of the small to the ways of the large.
fn narrow(small: &Net, class: u8) -> Net {
    let n = small.links.len();
    if class == 1 {
        // Each step needs a free square of 2 x 2 on one side of it; the corner bits tell where there is one.
        let links = small.links.iter().map(|l| {
            let square = |i: usize| l & (1 << i) != 0;
            let mut out = l & 0xF0;
            for (side, two) in [(0, [7, 4]), (1, [4, 5]), (2, [5, 6]), (3, [6, 7])] {
                if square(two[0]) || square(two[1]) {
                    out |= 1 << side;
                }
            }
            out
        });
        let links = links.collect::<Vec<u8>>();
        let fit = links.iter().map(|l| *l != 0).collect::<Vec<_>>();
        return label(small.wide, small.high, links, &fit);
    }
    let fit = small.links.iter().map(|l| *l == 255).collect::<Vec<_>>();
    let mut links = vec![0u8; n];
    for i in (0..n).filter(|i| fit[*i]) {
        for (d, (x, y)) in DIRS.iter().enumerate() {
            // Never outside the map: a tile at its edge has not all its neighbours.
            if fit[(i as i32 + y * small.wide + x) as usize] {
                links[i] |= 1 << d;
            }
        }
    }
    label(small.wide, small.high, links, &fit)
}

fn label(wide: i32, high: i32, links: Vec<u8>, fit: &[bool]) -> Net {
    let mut label = vec![0u16; links.len()];
    let mut last = 0u16;
    let mut open = Vec::new();
    for start in 0..links.len() {
        if !fit[start] || label[start] != 0 {
            continue;
        }
        last = last.saturating_add(1);
        label[start] = last;
        open.push(start);
        while let Some(n) = open.pop() {
            for (i, (x, y)) in DIRS.iter().enumerate() {
                if links[n] & (1 << i) != 0 {
                    let m = (n as i32 + y * wide + x) as usize;
                    if label[m] == 0 {
                        label[m] = last;
                        open.push(m);
                    }
                }
            }
        }
    }
    Net { wide, high, links, label }
}

/// The labels one can start from: of the tile itself, or, when something stands on it, of the open tiles round that.
fn doors(net: &Net, t: Tile) -> (Vec<u16>, i32) {
    if net.label(t) != 0 {
        return (vec![net.label(t)], 0);
    }
    for ring in 1..=4 {
        let of =
            |r: i32| ring_of(i32::from(t.x), i32::from(t.y), r).filter_map(|(x, y)| net.nr(x, y)).map(|n| net.label[n]).filter(|l| *l != 0);
        let mut found: Vec<u16> = of(ring).collect();
        if !found.is_empty() {
            // Even sizes have their far sides one tile further.
            found.extend(of(ring + 1));
            found.sort_unstable();
            found.dedup();
            return (found, ring);
        }
    }
    (Vec::new(), 0)
}

/// Is there any way? From or to a building or a crystal: from or to the ground beside it. Costs about 10 microseconds.
pub fn reachable(w: &World, from: Tile, to: Tile, moves: Moves) -> bool {
    if !w.map.holds(from) || !w.map.holds(to) {
        return false;
    }
    if moves == Moves::Flies {
        return true;
    }
    let mut atlas = Atlas::take(&w.map);
    atlas.need(moves, 0);
    let found = atlas.net(moves, 0).is_some_and(|net| {
        let (a, b) = (doors(net, from).0, doors(net, to).0);
        a.iter().any(|l| b.contains(l))
    });
    atlas.give();
    found
}

/// Roughly how many tiles long the way is, `None` without one. The first question for a goal costs a fifth of a millisecond, further
/// ones with the same goal almost nothing: ask from many places to one, not the other way round.
pub fn steps(w: &World, from: Tile, to: Tile, moves: Moves) -> Option<u32> {
    if !w.map.holds(from) || !w.map.holds(to) {
        return None;
    }
    if moves == Moves::Flies {
        return Some(from.far(to) / 10);
    }
    let mut atlas = Atlas::take(&w.map);
    atlas.need(moves, 0);
    let ring = atlas.net(moves, 0).map_or(0, |net| doors(net, to).1);
    let size = if ring == 0 { 0 } else { (2 * ring - 1) as u8 };
    let field = atlas.field(Key { tile: to, size: (size, size), moves, class: 0 });
    let far = atlas.far(field);
    let least = (0..=3).find_map(|r| {
        let around = ring_of(i32::from(from.x), i32::from(from.y), r).filter_map(|(x, y)| w.map.at(x, y));
        around.filter_map(|t| far.get(w.map.nr(t)).copied()).filter(|d| *d != FAR).min()
    });
    atlas.give();
    least.map(|d| u32::from(d) / 10)
}
