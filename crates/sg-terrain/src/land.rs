//! The map as a net of points, half a metre apart. All that lies on the ground uses the same points, so nothing gapes.

use crate::look::{Place, cloud, hash, pool, smooth};
use bevy::math::{Vec2, Vec3};
use sg_contract::{Cell, Ground, Map, ONE, Pos, Tile};
use sg_view::{BASIN, STEP, TILE};

/// Pieces of a tile along a side; points of a tile.
pub const STEPS: i32 = 4;
pub const SIDE: usize = STEPS as usize + 1;
/// Tiles along a side of a chunk.
pub const CHUNK: i32 = 16;
const PIECE: f32 = TILE / STEPS as f32;

/// A tile: its cell, and its height as `a + b * u + c * v`, both 0 to 1 over the tile. Taken from [`sg_view::height`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lot {
    pub cell: Cell,
    a: f32,
    b: f32,
    c: f32,
    /// All eight round it are of its kind, so the painter has nothing to measure; and there is water within two tiles.
    alike: bool,
    by_water: bool,
}
impl Lot {
    fn high(&self, u: f32, v: f32) -> f32 {
        self.a + self.b * u + self.c * v
    }
    pub fn base(&self) -> f32 {
        f32::from(self.cell.level) * STEP
    }
    pub fn water(&self) -> bool {
        matches!(self.cell.ground, Ground::Basin | Ground::Deep)
    }
    pub fn rock(&self) -> bool {
        self.cell.ground == Ground::Rock
    }
    /// Where it stands among its neighbours: at a border between two of these the line between them is rounded.
    fn rank(&self) -> f32 {
        let of = match self.cell.ground {
            Ground::Deep => -2.0,
            Ground::Basin => -1.0,
            Ground::Land => 0.0,
            Ground::Rock => 1.5,
        };
        f32::from(self.cell.level) * 3.0 + of
    }
    /// What the picture of the ground depends on.
    fn same_look(&self, o: &Lot) -> bool {
        let k = |l: &Lot| (l.cell.ground, l.cell.level, l.cell.ramp, l.decor());
        k(self) == k(o) && (self.a, self.b, self.c) == (o.a, o.b, o.c)
    }
    pub fn decor(&self) -> u8 {
        if self.cell.blocked { 0 } else { self.cell.decor }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Land {
    pub wide: i32,
    pub high: i32,
    lots: Vec<Lot>,
    /// By point of the net: how far it has moved so that shores and cliffs run round instead of from tile to tile.
    drift: Vec<Vec2>,
}
impl Land {
    pub fn of(map: &Map) -> Land {
        let lots = map.tiles().map(|t| lot(map, t)).collect();
        let mut land = Land { wide: i32::from(map.wide), high: i32::from(map.high), lots, drift: Vec::new() };
        land.survey();
        land
    }
    /// What follows from the neighbours.
    fn survey(&mut self) {
        for z in 0..self.high {
            for x in 0..self.wide {
                let mine = self.at(x, z);
                let round = |reach: i32| (-reach..=reach).flat_map(move |b| (-reach..=reach).map(move |a| (x + a, z + b)));
                let same = |l: Lot| l.cell.level == mine.cell.level && l.cell.ground == mine.cell.ground && !l.cell.ramp;
                let alike = round(1).all(|(a, b)| same(self.at(a, b)));
                let by_water = round(2).any(|(a, b)| self.at(a, b).water());
                if let Some(l) = self.lots.get_mut((z * self.wide + x) as usize) {
                    (l.alike, l.by_water) = (alike, by_water);
                }
            }
        }
        let (wide, high) = (self.wide * STEPS + 1, self.high * STEPS + 1);
        // First along the sides of the tiles, then inside of them, so that all points between go along.
        let mut drift = vec![Vec2::ZERO; (wide * high) as usize];
        let border = |n: i32| n % STEPS == 0;
        for j in 0..high {
            for i in (0..wide).filter(|i| border(*i) || border(j)) {
                drift[(j * wide + i) as usize] = self.pull(i, j);
            }
        }
        for j in (0..high).filter(|j| !border(*j)) {
            for i in (0..wide).filter(|i| !border(*i)) {
                let (i0, j0) = (i - i % STEPS, j - j % STEPS);
                let (i1, j1) = (i0 + STEPS, j0 + STEPS);
                let (u, v) = ((i - i0) as f32 / STEPS as f32, (j - j0) as f32 / STEPS as f32);
                let at = |i: i32, j: i32| drift[(j * wide + i) as usize];
                let sides = at(i, j0).lerp(at(i, j1), v) + at(i0, j).lerp(at(i1, j), u);
                let corners = at(i0, j0).lerp(at(i1, j0), u).lerp(at(i0, j1).lerp(at(i1, j1), u), v);
                let way = sides - corners;
                drift[(j * wide + i) as usize] = way;
            }
        }
        self.drift = drift;
    }
    /// How far a point on the side of a tile moves so that the border it lies on becomes round: to where the higher and the lower
    /// ground hold the balance.
    fn pull(&self, i: i32, j: i32) -> Vec2 {
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for (_, _, l) in self.round(i, j) {
            if l.cell.ramp {
                return Vec2::ZERO;
            }
            (low, high) = (low.min(l.rank()), high.max(l.rank()));
        }
        if high - low < 0.1 {
            return Vec2::ZERO;
        }
        // The share of higher ground in a square round the place, in tiles.
        const REACH: f32 = 0.75;
        let share = |x: f32, z: f32| {
            let mut sum = 0.0;
            for b in (z - REACH).floor() as i32..=(z + REACH).floor() as i32 {
                for a in (x - REACH).floor() as i32..=(x + REACH).floor() as i32 {
                    let over = |p: f32, n: i32| ((p + REACH).min(n as f32 + 1.0) - (p - REACH).max(n as f32)).max(0.0);
                    sum += over(x, a) * over(z, b) * ((self.at(a, b).rank() - low) / (high - low)).clamp(0.0, 1.0);
                }
            }
            sum / (4.0 * REACH * REACH)
        };
        let (x, z) = (i as f32 / STEPS as f32, j as f32 / STEPS as f32);
        let slope = Vec2::new(share(x + 0.2, z) - share(x - 0.2, z), share(x, z + 0.2) - share(x, z - 0.2)) / 0.4;
        let steep = slope.length_squared();
        if steep < 0.02 {
            return Vec2::ZERO;
        }
        (slope * ((0.5 - share(x, z)) / steep) * TILE).clamp_length_max(0.62)
    }
    fn drift(&self, i: i32, j: i32) -> Vec2 {
        let (wide, high) = (self.wide * STEPS, self.high * STEPS);
        let nr = j.clamp(0, high.max(0)) * (wide + 1) + i.clamp(0, wide.max(0));
        self.drift.get(nr as usize).copied().unwrap_or_default()
    }
    /// Beyond the edge of the map the last tiles go on.
    pub fn at(&self, x: i32, z: i32) -> Lot {
        let (x, z) = (x.clamp(0, (self.wide - 1).max(0)), z.clamp(0, (self.high - 1).max(0)));
        self.lots.get((z * self.wide + x) as usize).copied().unwrap_or_default()
    }
    /// Takes over what has changed; says which tiles look different now.
    pub fn renew(&mut self, map: &Map) -> Vec<(i32, i32)> {
        let mut new = Vec::new();
        let mut moved = false;
        for (nr, t) in map.tiles().enumerate() {
            let Some(old) = self.lots.get_mut(nr) else { break };
            if old.cell == map[t] {
                continue;
            }
            let now = Lot { alike: old.alike, by_water: old.by_water, ..lot(map, t) };
            let k = |c: &Cell| (c.ground, c.level, c.ramp);
            moved |= k(&old.cell) != k(&now.cell);
            if !old.same_look(&now) {
                new.push((i32::from(t.x), i32::from(t.y)));
            }
            *old = now;
        }
        if moved {
            self.survey();
        }
        new
    }
    /// Metres outside of the map.
    pub fn outside(&self, p: Vec3) -> f32 {
        let far = Vec2::new(self.wide as f32, self.high as f32) * TILE;
        let q = Vec2::new(p.x, p.z);
        q.distance(q.clamp(Vec2::ZERO, far))
    }
    /// The tiles that share a point of the net: one, two or four.
    fn round(&self, i: i32, j: i32) -> impl Iterator<Item = (i32, i32, Lot)> + '_ {
        let of = |n: i32| (if n.rem_euclid(STEPS) == 0 { n.div_euclid(STEPS) - 1 } else { n.div_euclid(STEPS) })..=n.div_euclid(STEPS);
        of(j).flat_map(move |z| of(i).map(move |x| (x, z, self.at(x, z))))
    }
    /// The plain height of tile `x`, `z` at a point of the net.
    fn plain(l: &Lot, x: i32, z: i32, i: i32, j: i32) -> f32 {
        l.high((i - x * STEPS) as f32 / STEPS as f32, (j - z * STEPS) as f32 / STEPS as f32)
    }
    /// Where a point of the net lies in the picture, seen as a part of tile `x`, `z`: at a cliff each side has its own height.
    pub fn point(&self, x: i32, z: i32, i: i32, j: i32) -> Vec3 {
        let mine = self.at(x, z);
        let own = Self::plain(&mine, x, z, i, j);
        let (px, pz) = (i as f32 * PIECE, j as f32 * PIECE);
        let mut still = false;
        let mut border = own;
        let mut shore = false;
        for (a, b, l) in self.round(i, j) {
            still |= l.cell.ramp;
            let there = Self::plain(&l, a, b, i, j);
            // Banks: the lower side of water's edge rises to the upper one within half a metre.
            if mine.water() && there > border && there - own < 2.0 * BASIN + 0.1 {
                border = there;
                shore = true;
            }
            if mine.rock() && l.rock() {
                border = border.max(there);
            }
        }
        let y = match mine.cell.ground {
            _ if shore => border - 0.02,
            Ground::Land if still => own,
            Ground::Land => own - dip(px, pz),
            Ground::Basin => own - 0.20 * pool(px, pz) - 0.03 * cloud(px, pz, 0.7, 13),
            Ground::Deep => own - 0.2 - 0.9 * cloud(px, pz, 0.35, 14),
            Ground::Rock => border + self.rise(px, pz),
        };
        let wander = |k: i32| if still { 0.0 } else { (hash(i, k, j) - 0.5) * 0.30 };
        let drift = self.drift(i, j);
        Vec3::new(px + drift.x + wander(21), y, pz + drift.y + wander(22))
    }
    /// How high a rock stands over its level: steep from its foot, broken on top.
    fn rise(&self, x: f32, z: f32) -> f32 {
        let d = self.far(x, z, 2, |l| !l.rock()).min(4.0);
        if d < 0.01 {
            return 0.0;
        }
        let rough = cloud(x, z, 0.45, 15);
        (0.7 + 1.5 * smooth(0.2, 1.6, d) + 0.5 * smooth(1.5, 4.0, d)) * (0.55 + 0.75 * rough) + 0.35 * cloud(x, z, 1.7, 16)
    }
    /// Metres to the nearest tile of a sort, looking `reach` tiles far; else 9.
    pub fn far(&self, x: f32, z: f32, reach: i32, sort: impl Fn(&Lot) -> bool) -> f32 {
        let (tx, tz) = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
        let mut best = 81.0_f32;
        let p = Vec2::new(x, z);
        for b in tz - reach..=tz + reach {
            for a in tx - reach..=tx + reach {
                if sort(&self.at(a, b)) {
                    let low = Vec2::new(a as f32, b as f32) * TILE;
                    best = best.min(p.distance_squared(p.clamp(low, low + Vec2::splat(TILE))));
                }
            }
        }
        best.sqrt()
    }
    /// For the painter. `x`, `z`: the tile the place belongs to. The place itself is that on the plain net, before it was rounded, with the true height.
    pub fn place(&self, x: i32, z: i32, p: Vec3) -> Place {
        let mine = self.at(x, z);
        let base = mine.base();
        let (px, pz) = (p.x, p.z);
        let mut out = Place {
            level: mine.cell.level,
            high: if mine.cell.ramp { p.y / STEP } else { f32::from(mine.cell.level) },
            ramp: if mine.cell.ramp { 0.8 } else { 0.0 },
            water: 9.0,
            wall: 9.0,
            edge: 9.0,
            outside: self.outside(p),
        };
        if mine.by_water && !mine.water() {
            out.water = self.far(px, pz, 2, |l| l.water() && l.cell.level == mine.cell.level);
        }
        if !mine.alike {
            if !mine.water() && !mine.cell.ramp {
                out.ramp = 0.8 * (1.0 - smooth(0.0, 1.8, self.far(px, pz, 1, |l| l.cell.ramp)));
            }
            out.wall = self.far(px, pz, 1, |l| (l.base() > base + 0.1 && !l.cell.ramp && !mine.cell.ramp) || (l.rock() && !mine.rock()));
            out.edge = self.far(px, pz, 1, |l| l.base() < base - 0.1 && !l.cell.ramp);
            if mine.water() {
                out.edge = self.far(px, pz, 1, |l| !l.water());
            }
        }
        out
    }
    /// How the ground of tile `x`, `z` rises at a point of the net, metres a metre to the east and to the south. Where ramps begin and
    /// end it lies between the two, so that the light bends there instead of breaking.
    pub fn lean(&self, x: i32, z: i32, i: i32, j: i32) -> Vec2 {
        let own = Self::plain(&self.at(x, z), x, z, i, j);
        let (mut sum, mut count) = (Vec2::ZERO, 0.0_f32);
        for (a, b, l) in self.round(i, j) {
            if l.cell.ground == Ground::Land && (Self::plain(&l, a, b, i, j) - own).abs() < 0.06 {
                sum += Vec2::new(l.b, l.c) / TILE;
                count += 1.0;
            }
        }
        sum / count.max(1.0)
    }
    /// The way down from a point at a cliff, level and one long.
    pub fn down(&self, i: i32, j: i32) -> Vec2 {
        let p = Vec2::new(i as f32, j as f32) / STEPS as f32;
        let lots: Vec<(Vec2, f32)> =
            self.round(i, j).map(|(x, z, l)| (Vec2::new(x as f32 + 0.5, z as f32 + 0.5) - p, Self::plain(&l, x, z, i, j))).collect();
        let most = lots.iter().fold(f32::MIN, |m, l| m.max(l.1));
        lots.iter().map(|(way, y)| *way * (most - y)).sum::<Vec2>().normalize_or_zero()
    }
    /// Height of the drawn ground at a place, well enough for things that lie on it.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let (tx, tz) = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
        let l = self.at(tx, tz);
        let y = l.high(x / TILE - tx as f32, z / TILE - tz as f32);
        if l.rock() { y + self.rise(x, z) } else { y - 0.02 }
    }
}
fn lot(map: &Map, t: Tile) -> Lot {
    let y = |u: i32, v: i32| sg_view::height(map, Pos { x: i32::from(t.x) * ONE + u * ONE / 4, y: i32::from(t.y) * ONE + v * ONE / 4 });
    let first = y(1, 1);
    let (b, c) = ((y(3, 1) - first) * 2.0, (y(1, 3) - first) * 2.0);
    Lot { cell: map[t], a: first - b / 4.0 - c / 4.0, b, c, ..Lot::default() }
}
/// Dry sand is not quite flat: at most this deep under the true height, so that nothing sinks in.
pub fn dip(x: f32, z: f32) -> f32 {
    0.05 * cloud(x, z, 0.55, 17)
}
