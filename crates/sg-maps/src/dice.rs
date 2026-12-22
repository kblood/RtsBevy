//! "Uncharted Shore": a coast drawn anew from the seed of the game. Two players get a map that looks the same after half a turn, three or
//! four one that looks the same after each quarter.
//!
//! It is not noise: the dice choose one of a few kinds of coast, turn or mirror it, and move its parts within what keeps it a good map. Then
//! the drawing is looked over ([`fit`]); one that fails is thrown away and the next number drawn.

use crate::{
    home::Home,
    paint::{Paint::*, Painter, Side, Turns, sides},
};
use sg_contract::*;

const TRIES: u64 = 24;
/// The number of a drawing known to be good, for two and for more players, should all others fail.
const SAFE: [u64; 2] = [1, 1];
/// Tiles from a base in which nothing is strewn.
const CLEAR: i32 = 14;
/// From home to home on foot, in tiles.
const WAY: std::ops::RangeInclusive<usize> = 70..=230;
/// Ground to build on within [`YARD`] tenths of a tile of a main building, at home and at the other bases.
const ROOM: [usize; 2] = [120, 80];
const YARD: u32 = 110;

type At = (i32, i32);

/// A map for so many players.
pub fn dice(seed: u64, players: usize) -> (World, Vec<Home>) {
    let four = players > 2;
    for nr in 0..TRIES {
        let coast = Coast::draw(seed.wrapping_add(nr.wrapping_mul(0x9E37_79B9_7F4A_7C15)), four);
        let bases = coast.bases.clone();
        let (w, homes) = coast.p.finish();
        if fit(&w, &homes, &bases, four).is_ok() {
            return (w, homes);
        }
    }
    Coast::draw(SAFE[usize::from(four)], four).p.finish()
}

/// Everything is thought of with the first home in the north-west; `swap` and `flip` then lay the drawing down another way.
struct Coast {
    p: Painter,
    d: Dice,
    size: i32,
    four: bool,
    swap: bool,
    flip: bool,
    /// Middles of all bases as painted; the first is a home.
    bases: Vec<At>,
}
impl Coast {
    fn draw(seed: u64, four: bool) -> Coast {
        let mut d = Dice::new(seed);
        let (size, turns) = if four { (128, Turns::Quarter) } else { (100, Turns::Half) };
        let (shores, swap, flip) = (d.roll(), d.chance(500), d.chance(500));
        let mut c = Coast { p: Painter::new(size, size, turns, shores), d, size: size.into(), four, swap, flip, bases: Vec::new() };
        c.p.rim(2, Rock);
        match (four, c.d.below(if four { 3 } else { 4 })) {
            (false, 0) => c.bays(),
            (false, 1) => c.strait(),
            (false, 2) => c.river(),
            (false, _) => c.long_shore(),
            (true, 0) => c.channels(),
            (true, 1) => c.shoal(),
            (true, _) => c.inner_sea(),
        }
        c.scatter();
        c
    }

    // --- The brush, laid down as `swap` and `flip` say.

    /// `tile`: 1 for a tile, 0 for a corner between tiles.
    fn lay(&self, (x, y): At, tile: i32) -> At {
        let (x, y) = if self.swap { (y, x) } else { (x, y) };
        if self.flip { (self.size - tile - x, y) } else { (x, y) }
    }
    fn side(&self, s: Side) -> Side {
        use Side::*;
        let s = match s {
            _ if !self.swap => s,
            N => W,
            W => N,
            E => S,
            S => E,
            Ne => Sw,
            Sw => Ne,
            Nw | Se => s,
        };
        match s {
            _ if !self.flip => s,
            W => E,
            E => W,
            Nw => Ne,
            Ne => Nw,
            Sw => Se,
            Se => Sw,
            N | S => s,
        }
    }
    fn blob(&mut self, at: At, (rx, ry): At, paint: crate::paint::Paint) {
        let r = if self.swap { (ry, rx) } else { (rx, ry) };
        self.p.blob(self.lay(at, 0), r, paint);
    }
    fn band(&mut self, places: &[At], half: i32, paint: crate::paint::Paint) {
        let places: Vec<At> = places.iter().map(|a| self.lay(*a, 1)).collect();
        self.p.band(&places, half, paint);
    }
    fn corners(&self, a: At, b: At) -> (At, At) {
        let (a, b) = (self.lay(a, 1), self.lay(b, 1));
        ((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)))
    }
    fn rect(&mut self, a: At, b: At, paint: crate::paint::Paint) {
        let (a, b) = self.corners(a, b);
        self.p.rect(a, b, paint);
    }
    fn ramp(&mut self, a: At, b: At, up: Side) {
        let (a, b) = self.corners(a, b);
        self.p.ramp(a, b, self.side(up), 0);
    }
    fn start(&mut self, at: At, back: Side) {
        let laid = self.lay(at, 0);
        self.bases.push(laid);
        self.p.start(laid, 1, self.side(back));
    }
    fn base(&mut self, at: At, level: u8, back: Side) {
        let laid = self.lay(at, 0);
        self.bases.push(laid);
        self.p.base(laid, level, self.side(back), 7);
    }
    /// About there.
    fn near(&mut self, (x, y): At, off: i32) -> At {
        (x + self.d.between(-off, off), y + self.d.between(-off, off))
    }
    /// Deep water with shallows along it.
    fn water(&mut self, places: &[At], half: i32, shallows: i32) {
        self.band(places, half + shallows, Basin);
        self.band(places, half, Deep);
    }

    // --- Homes.

    /// A plateau in the corner with crags at its back and one ramp to the south, where the second base lies. Gives back the home.
    fn corner(&mut self, natural: At) -> At {
        let h = if self.four { (19, 19) } else { (18, 18) };
        let h = self.near(h, 1);
        self.rect((0, 0), (h.0 + 16, h.1 - 9), Rock);
        self.rect((0, 0), (h.0 - 9, h.1 + 14), Rock);
        let r = (self.d.between(16, 18), self.d.between(15, 16));
        self.blob((h.0 + 1, h.1 + 1), r, Land(1));
        self.p.rim(2, Rock);
        self.start(h, Side::Nw);
        self.base(natural, 0, Side::W);
        let x = h.0 + self.d.between(1, 5);
        self.ramp((x, h.1 + 16), (x + 5, h.1 + 20), Side::N);
        h
    }
    /// A shoulder of rock that makes the second base easier to hold.
    fn shoulder(&mut self, natural: At) {
        let y = natural.1 + self.d.between(-3, 3);
        self.blob((natural.0 + 14, y), (2, 4), Rock);
    }
    /// A beach below the plateau that only swimmers and flyers reach, with a narrow way up. The sea lies north of it.
    fn landing(&mut self, h: At) {
        let (x, y) = (h.0 + 20, h.1 - 10);
        self.rect((x - 1, y), (x + 7, y + 9), Rock);
        self.rect((x, y), (x + 5, y + 6), Land(0));
        self.band(&[(x + 14, y - 2), (x + 1, y - 2)], 2, Deep);
        self.ramp((x - 4, y + 3), (x - 1, y + 5), Side::W);
    }

    // --- Coasts for two: the north-east corner here is the south-west one of the other.

    /// A bay in each free corner, with an arm to the back of the plateau.
    fn bays(&mut self) {
        let s = self.size;
        let bay = self.near((s - 13, 14), 2);
        let r = (self.d.between(17, 21), self.d.between(14, 17));
        self.blob(bay, (r.0 + 4, r.1 + 3), Basin);
        self.blob(bay, r, Deep);
        let bend = self.near((57, 6), 1);
        self.band(&[(s - 24, 9), bend, (41, 7)], 4, Deep);
        let tongue = self.near((s - 9, 35), 2);
        self.band(&[(s - 11, 26), tongue], 3, Deep);
        let (natural, third, knoll) = (self.near((16, 48), 1), self.near((53, 23), 2), self.near((34, 63), 1));
        self.tidal_middle(0);
        let h = self.corner(natural);
        self.shoulder(natural);
        self.base(third, 0, Side::N);
        if self.d.chance(600) {
            self.blob(knoll, (11, 9), Land(1));
            self.base(knoll, 1, Side::Sw);
            self.ramp((knoll.0 + 10, knoll.1 - 4), (knoll.0 + 13, knoll.1 + 1), Side::W);
        } else {
            self.base(knoll, 0, Side::Sw);
        }
        self.landing(h);
    }
    /// A strait from corner to corner: one dry bridge in the middle, a ford on each side of it.
    fn strait(&mut self) {
        let s = self.size;
        let (b, c) = (self.near((78, 21), 3), self.near((64, 38), 3));
        let half = self.d.between(3, 4);
        self.water(&[(s - 4, 8), b, c, (s / 2, s / 2)], half, 2);
        self.blob((s - 5, 7), (16, 11), Deep);
        let ford = ((b.0 + c.0) / 2, (b.1 + c.1) / 2);
        self.blob(ford, (9, 7), Basin);
        let reach = self.d.between(9, 11);
        for paint in [Land(0), Free] {
            self.band(&[(s / 2 - reach, s / 2 - reach), (s / 2 + reach, s / 2 + reach)], 3, paint);
        }
        let (natural, third, fourth) = (self.near((16, 46), 1), self.near((52, 17), 2), (12, 70 + self.d.between(-1, 1)));
        self.corner(natural);
        self.shoulder(natural);
        self.base(third, 0, Side::N);
        self.base(fourth, 0, Side::W);
        let ear = self.near((40, 32), 2);
        self.blob(ear, (5, 3), Basin);
    }
    /// A lake in the middle and a river from it to the north and to the south, each with a bridge and a ford.
    fn river(&mut self) {
        let m = self.size / 2;
        let r = (self.d.between(9, 12), self.d.between(11, 14));
        self.blob((m, m), (r.0 + 4, r.1 + 4), Basin);
        let (bend, mouth) = (self.near((51, 25), 1), self.near((53, 2), 1));
        let half = self.d.between(2, 3);
        self.water(&[(m, m), bend, mouth], half, 2);
        self.blob((mouth.0, 1), (9, 6), Deep);
        self.blob((m, m), r, Deep);
        self.p.round((m, m), (3, 3), 0, Rock);
        let y = 13 + self.d.between(-1, 1);
        for paint in [Land(0), Free] {
            self.rect((bend.0 - 8, y - 2), (mouth.0 + 9, y + 2), paint);
        }
        self.blob((bend.0, bend.1 + 3), (8, 4), Basin);
        let (natural, third, fourth) = (self.near((16, 48), 1), self.near((14, 77), 1), self.near((34, 80), 1));
        self.corner(natural);
        self.base(third, 0, Side::Sw);
        self.base(fourth, 0, Side::S);
        let pool = self.near((28, 63), 2);
        self.blob(pool, (6, 3), Basin);
    }
    /// The sea along two whole sides, a fjord in each; homes stand halfway up, their second base on the beach.
    fn long_shore(&mut self) {
        let s = self.size;
        let (a, b) = (self.near((32, 3), 1), self.near((70, 3), 1));
        let wide = self.d.between(3, 4);
        self.water(&[(2, 3), a, b, (s - 3, 3)], wide, 2);
        let (neck, tip) = (self.near((67, 15), 1), self.near((64, 30), 2));
        self.water(&[(b.0 - 2, 3), neck, tip], 3, 2);
        // The open sea has no shallows in it.
        self.band(&[(2, 3), a, b, (s - 3, 3)], wide, Deep);
        self.blob((tip.0, tip.1 + 2), (7, 5), Basin);
        self.tidal_middle(1);
        let (h, natural) = ((16, 47 + self.d.between(-1, 1)), self.near((22, 18), 1));
        self.rect((0, h.1 - 13), (6, h.1 + 13), Rock);
        let wide = self.d.between(15, 17);
        self.blob((h.0, h.1 - 1), (wide, 14), Land(1));
        self.p.rim(1, Rock);
        self.start(h, Side::W);
        self.base(natural, 0, Side::N);
        let x = h.0 + self.d.between(0, 5);
        self.ramp((x, h.1 - 17), (x + 5, h.1 - 14), Side::S);
        let (third, fourth) = (self.near((50, 18), 1), self.near((18, 79), 1));
        self.base(third, 0, Side::N);
        self.base(fourth, 0, Side::W);
        self.blob((natural.0 + 14, natural.1 + 8), (2, 3), Rock);
    }
    /// What lies between the homes where no water parts them. `from` 1 leaves the pans out: they need homes in corners.
    fn tidal_middle(&mut self, from: u32) {
        let m = self.size / 2;
        match from + self.d.below(3 - from) {
            0 => {
                // Two pans and a dry ridge between them.
                let (pan, arm) = (self.near((m - 6, m - 9), 1), self.near((37, 31), 1));
                let r = (self.d.between(7, 9), self.d.between(5, 7));
                self.band(&[pan, arm], 3, Basin);
                self.blob(pan, r, Basin);
            }
            1 => {
                // One pan with a deep eye; dry round its ends.
                let r = (self.d.between(11, 13), self.d.between(9, 12));
                self.blob((m, m), r, Basin);
                self.blob((m, m), (5, 3), Deep);
            }
            _ => {
                // A tidal creek across, with a causeway.
                let (a, b) = (self.near((m + 14, m - 16), 2), self.near((m + 8, m - 5), 2));
                self.band(&[a, b, (m, m)], 5, Basin);
                self.blob(a, (3, 2), Deep);
                for paint in [Land(0), Free] {
                    self.band(&[(m - 9, m - 9), (m + 9, m + 9)], 3, paint);
                }
            }
        }
    }

    // --- Coasts for four: the west side is painted, the others follow. The home of the neighbour begins at y = 92.

    /// A channel from each side of the map to a lake, with a bridge near the edge and a ford near the lake.
    fn channels(&mut self) {
        let m = self.size / 2;
        let r = self.d.between(9, 12);
        self.blob((m, m), (r + 7, r + 7), Basin);
        let (a, b) = (self.near((28, 84), 1), self.near((43, 77), 2));
        self.water(&[(3, 84), a, b, (m - 6, m + 5)], 3, 1);
        self.blob((3, 84), (12, 6), Deep);
        self.blob((m, m), (r, r), Deep);
        self.p.round((m, m), (3, 3), 0, Rock);
        let natural = self.near((16, 52), 1);
        self.corner(natural);
        self.shoulder(natural);
        let third = self.near((31, 69), 1);
        self.base(third, 0, Side::Sw);
        self.rich_knoll();
        let x = 25 + self.d.between(-1, 1);
        for paint in [Land(0), Free] {
            self.rect((x, 76), (x + 4, 91), paint);
        }
        let ford = self.near((48, 74), 1);
        self.blob(ford, (5, 7), Basin);
    }
    /// Bays on all sides; in the middle a shoal with the richest salt, which one wades to.
    fn shoal(&mut self) {
        let m = self.size / 2;
        let r = self.d.between(15, 17);
        self.blob((m, m), (r, r), Basin);
        self.p.round((m, m), (8, 8), 2, Land(0));
        for at in [(m - 5, m - 2), (m - 5, m), (m - 4, m + 2)] {
            self.p.crystal(at, 2000);
        }
        let (bay, tip) = (self.near((6, 78), 1), (17, 77 + self.d.between(-1, 1)));
        self.blob(bay, (17, 9), Basin);
        self.water(&[bay, tip], 3, 2);
        self.blob(bay, (14, 7), Deep);
        let natural = self.near((16, 52), 1);
        self.corner(natural);
        self.shoulder(natural);
        let third = self.near((50, 39), 1);
        if self.d.chance(500) {
            self.blob(third, (11, 9), Land(1));
            self.base(third, 1, Side::Nw);
            self.ramp((third.0 - 4, third.1 + 10), (third.0 + 1, third.1 + 13), Side::N);
        } else {
            self.base(third, 0, Side::Nw);
        }
    }
    /// One wide water in the middle, and shallow creeks from it to each edge with a dry way across.
    fn inner_sea(&mut self) {
        let m = self.size / 2;
        let r = self.d.between(15, 18);
        self.blob((m, m), (r + 5, r + 5), Basin);
        let bend = self.near((26, 83), 2);
        self.band(&[(2, 82), bend, (m - 10, m + 9)], 4, Basin);
        self.blob((2, 82), (9, 5), Deep);
        self.blob((m, m), (r, r), Deep);
        let isle = self.d.between(4, 6);
        self.p.round((m, m), (isle, isle), 2, Rock);
        let natural = self.near((16, 52), 1);
        self.corner(natural);
        self.shoulder(natural);
        let third = self.near((35, 64), 1);
        self.base(third, 0, Side::W);
        self.rich_knoll();
        let x = bend.0 + self.d.between(-3, 3);
        for paint in [Land(0), Free] {
            self.rect((x - 3, 74), (x + 2, 91), paint);
        }
    }
    /// Four rich crystals over the way to the middle: by the ramp, or over the cliff for those who climb.
    fn rich_knoll(&mut self) {
        let k = self.near((46, 38), 1);
        self.blob(k, (7, 6), Land(1));
        for (dx, dy) in [(-3, -2), (-1, -3), (1, -3), (3, -2)] {
            let at = self.lay((k.0 + dx, k.1 + dy), 1);
            self.p.crystal(at, 2000);
        }
        self.ramp((k.0 - 2, k.1 + 6), (k.0 + 1, k.1 + 8), Side::N);
    }

    // --- Crags and pools on open ground, all lying the same way, as if one tide had made them.

    fn scatter(&mut self) {
        let grain = if self.d.chance(500) { 1 } else { -1 };
        let wanted = if self.four { 5 } else { 4 } + self.d.between(0, 1);
        let mut there: Vec<At> = Vec::new();
        for _ in 0..90 {
            if there.len() as i32 >= wanted {
                break;
            }
            let at = (self.d.between(8, self.size - 8), self.d.between(8, self.size - 8));
            let off = |i: &At, far: i32| (i.0 - at.0).pow(2) + (i.1 - at.1).pow(2) >= far * far;
            // From this place and from all its images.
            let apart = |b: &At, far: i32| off(b, far) && self.images(*b).iter().all(|i| off(i, far));
            if !self.open(at, 5)
                || !self.bases.iter().all(|b| apart(b, CLEAR))
                || !there.iter().all(|b| apart(b, 15))
                || !self.images(at).iter().all(|i| off(i, 9))
            {
                continue;
            }
            let (x, y) = at;
            if there.len() % 3 == 2 {
                self.p.blob(at, (4, 3), Basin);
            } else {
                self.p.band(&[(x - 2, y - 2 * grain), (x + 1, y + grain)], 1, Rock);
                self.p.blob(at, (2, 2), Rock);
            }
            there.push(at);
        }
    }
    /// Without itself.
    fn images(&self, (x, y): At) -> Vec<At> {
        let s = self.size;
        let mut all = vec![(s - x, s - y)];
        if self.four {
            all.extend([(s - y, x), (y, s - x)]);
        }
        if all[0] == (x, y) { Vec::new() } else { all }
    }
    /// Low land all round that nobody has a use for yet.
    fn open(&self, (x, y): At, far: i32) -> bool {
        (y - far..y + far).all(|y| {
            (x - far..x + far).all(|x| {
                let c = self.p.map.at(x, y).map(|t| self.p.map[t]);
                c.is_some_and(|c| c.ground == Ground::Land && c.level == 0 && !c.keep_free)
            })
        })
    }
}

/// Is this a map one would want to play on? Says what is wrong with it.
fn fit(w: &World, homes: &[Home], bases: &[At], four: bool) -> Result<(), String> {
    let (m, players) = (&w.map, if four { 4 } else { 2 });
    if homes.len() != players || homes.iter().any(|h| h.salt.len() != 8) {
        return Err("a home without its salt".into());
    }
    for (i, b) in bases.iter().enumerate() {
        let middle = Pos { x: b.0 * ONE, y: b.1 * ONE };
        let count = |good: Good| w.fields.iter().filter(|(_, f)| f.good == good && f.middle().dist(middle) <= 8 * ONE + ONE / 2).count();
        if count(Good::Salt) < if i == 0 { 8 } else { 7 } || count(Good::Glow) < 1 {
            return Err(format!("base {i} lacks salt or glow"));
        }
        let Some(at) = m.at(b.0, b.1) else { return Err(format!("base {i} is outside")) };
        let yard = |t: &Tile| {
            let c = &m[*t];
            c.ground == Ground::Land && c.level == m[at].level && !c.ramp && !c.keep_free && !c.blocked && t.far(at) <= YARD
        };
        if m.tiles().filter(yard).count() < ROOM[usize::from(i > 0)] {
            return Err(format!("base {i} has no room"));
        }
    }
    // High tide: over dry ground only, and with a tile to spare on each side, so that the largest get through.
    let dry = |t: Tile| {
        let beside = |x: i32, y: i32| m.at(x, y).is_some_and(|n| m[n].ground == Ground::Land && m.joined(t, n));
        let (x, y) = (i32::from(t.x), i32::from(t.y));
        m[t].ground == Ground::Land && (-1..=1).all(|dy| (-1..=1).all(|dx| (dx, dy) == (0, 0) || beside(x + dx, y + dy)))
    };
    let from = m.starts[0];
    let mut way = vec![usize::MAX; m.cells.len()];
    way[m.nr(from)] = 0;
    let mut line = std::collections::VecDeque::from([from]);
    while let Some(a) = line.pop_front() {
        for b in sides(m, a) {
            if way[m.nr(b)] == usize::MAX && m.joined(a, b) && dry(b) {
                way[m.nr(b)] = way[m.nr(a)] + 1;
                line.push_back(b);
            }
        }
    }
    // All homes, and this player's other bases; those of the others are the same, turned.
    for s in &m.starts[1..] {
        if !WAY.contains(&way[m.nr(*s)]) {
            return Err(format!("{} steps to {s:?}", way[m.nr(*s)]));
        }
    }
    if let Some(b) = bases.iter().position(|b| m.at(b.0, b.1).is_none_or(|t| way[m.nr(t)] == usize::MAX)) {
        return Err(format!("no dry way to base {b}"));
    }
    // Of a hundred tiles.
    let share = |g: Ground| m.cells.iter().filter(|c| c.ground == g).count() * 100 / m.cells.len();
    let (land, deep, basin) = (share(Ground::Land), share(Ground::Deep), share(Ground::Basin));
    if land < 50 || !(4..=25).contains(&deep) || !(3..=25).contains(&basin) {
        return Err(format!("land {land}, deep {deep}, basin {basin}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_fair(w: &World, four: bool) -> bool {
        let m = &w.map;
        let last = m.wide - 1;
        let turned = |t: Tile| if four { Tile::new(last - t.y, t.x) } else { Tile::new(last - t.x, last - t.y) };
        let same = |t: Tile| {
            let (a, b) = (&m[t], &m[turned(t)]);
            (a.ground, a.level, a.ramp, a.keep_free, a.blocked, a.decor) == (b.ground, b.level, b.ramp, b.keep_free, b.blocked, b.decor)
        };
        m.tiles().all(same)
    }
    /// The same seed is the same coast; every coast is fair and fit, four in five at the first try, and the safe ones always.
    #[test]
    fn three_hundred_coasts() {
        for four in [false, true] {
            let look = |nr: u64| {
                let c = Coast::draw(nr, four);
                let bases = c.bases.clone();
                let (w, homes) = c.p.finish();
                fit(&w, &homes, &bases, four)
            };
            assert_eq!(look(SAFE[usize::from(four)]), Ok(()));
            let mut bad = 0;
            for seed in 0..300 {
                if let Err(why) = look(seed) {
                    bad += 1;
                    println!("four {four}, {seed}: {why}");
                }
                let (w, homes) = dice(seed, if four { 4 } else { 2 });
                assert!(is_fair(&w, four), "{seed}");
                assert_eq!(homes.len(), if four { 4 } else { 2 });
                if seed % 50 == 0 {
                    assert_eq!(dice(seed, homes.len()).0.map.cells, w.map.cells);
                }
            }
            println!("four {four}: {bad} of 300 thrown away");
            assert!(bad < 75);
        }
    }
    /// First drawings, and what is wrong with them. `SEEDS=1,2 PLAYERS=2 cargo test -p sg-maps coasts_as_text -- --ignored --nocapture`
    #[test]
    #[ignore = "for looking at"]
    fn coasts_as_text() {
        let players = std::env::var("PLAYERS").ok().and_then(|p| p.parse().ok()).unwrap_or(2);
        for seed in std::env::var("SEEDS").unwrap_or("1".into()).split(',').filter_map(|s| s.parse().ok()) {
            let c = Coast::draw(seed, players > 2);
            let bases = c.bases.clone();
            let (w, homes) = c.p.finish();
            println!("{seed}\n{}{:?}", crate::sketch(&w), fit(&w, &homes, &bases, players > 2));
        }
    }
}
