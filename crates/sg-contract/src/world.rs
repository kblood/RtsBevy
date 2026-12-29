//! The whole game at one moment. Serialised, it is the save.

use crate::*;
use serde::{Deserialize, Serialize};

/// The value of `World::over` (and of `Event::Over`) when all went out in the same tick: nobody won. No team has this number.
pub const DRAW: u8 = u8::MAX;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct World {
    pub seed: u64,
    pub tick: u32,
    pub level: String,
    pub map: Map,
    pub players: Vec<Player>,
    pub units: Table<UnitId, Unit>,
    pub fields: Table<FieldId, Field>,
    pub wrecks: Table<WreckId, Wreck>,
    pub shots: Table<ShotId, Shot>,
    pub zones: Table<ZoneId, Zone>,
    pub tide: Tide,
    /// By player.
    pub known: Vec<Known>,
    pub income: Vec<Income>,
    pub minds: Vec<Mind>,
    /// Commands for later ticks.
    pub queue: Vec<Command>,
    /// Those of this tick, in order. Each lane picks out the ones that are its own.
    pub now: Vec<Command>,
    pub asks: Asks,
    /// The winning team; `DRAW` when all went out in the same tick. Saves from before it hold only teams.
    pub over: Option<u8>,
    /// Who stands where, by tile: made anew in `begin` and by `walk` after moving.
    #[serde(skip)]
    pub grid: Grid,
}

/// Units by squares of 4 tiles.
#[derive(Clone, Debug, Default)]
pub struct Grid {
    wide: usize,
    squares: Vec<Vec<(UnitId, Pos, i32)>>,
}
const SQUARE: i32 = 4 * ONE;

impl World {
    pub fn begin(&mut self) {
        self.tick += 1;
        let tick = self.tick;
        self.now = self.queue.extract_if(.., |c| c.tick <= tick).collect();
        for (_, u) in self.units.iter_mut() {
            u.was = u.at;
            u.ails.retain(|a| a.until > tick);
        }
        self.sort_grid();
    }
    /// New ones in, those who are gone out.
    pub fn end(&mut self, rules: &Rules) {
        let gone: Vec<UnitId> = self.units.iter().filter(|(_, u)| u.gone.is_some()).map(|r| r.0).collect();
        for id in &gone {
            if let Some(u) = self.units.get(*id)
                && let Some(size) = rules.kind(u.kind).size
                && !u.rig.packed
            {
                let at = u.at;
                self.block(at, size, false);
            }
        }
        self.units.retain(|_, u| u.gone.is_none());
        for n in std::mem::take(&mut self.asks.units) {
            self.put(rules, n);
        }
    }
    /// Puts one on the map at once: for `end` and for setting up a map.
    pub fn put(&mut self, rules: &Rules, n: NewUnit) -> UnitId {
        let k = rules.kind(n.kind);
        let hp = (k.hp * n.hp / 100).max(1);
        let mut u = Unit {
            kind: n.kind,
            player: n.player,
            at: n.at,
            was: n.at,
            face: n.face,
            aim: n.face,
            born: self.tick,
            hp: if n.site { (k.hp / 10).max(1) } else { hp },
            shield: if n.site { 0 } else { k.shield },
            energy: k.energy * 5,
            orders: n.orders,
            image_until: n.image_until,
            age: n.age,
            clip: if n.site { Clip::Build } else { Clip::Spawn },
            clip_from: self.tick,
            radius: k.radius,
            ..Unit::default()
        };
        u.fight.ready = vec![0; k.weapons.len()];
        if n.site {
            u.base.site = Some(Site::default());
        }
        if let Some(size) = k.size {
            self.block(n.at, size, true);
        }
        self.units.add(u)
    }
    /// `middle`: the true middle of the building, as in `Unit::at`.
    pub fn block(&mut self, middle: Pos, size: (u8, u8), on: bool) {
        for t in self.covered(middle, size) {
            self.map[t].blocked = on;
        }
        self.map.changes += 1;
    }
    pub fn covered(&self, middle: Pos, size: (u8, u8)) -> Vec<Tile> {
        let at = tile_of_middle(middle, size);
        footprint(at, size).filter_map(|(x, y)| self.map.at(x, y)).collect()
    }
    pub fn ask_unit(&mut self, n: NewUnit) {
        self.asks.units.push(n);
    }
    pub fn dice(&self, stream: Stream, who: u32) -> Dice {
        Dice::at(self.seed, self.tick, stream, who)
    }
    pub fn player(&self, p: PlayerId) -> &Player {
        &self.players[usize::from(p.0)]
    }
    pub fn player_mut(&mut self, p: PlayerId) -> &mut Player {
        &mut self.players[usize::from(p.0)]
    }
    pub fn player_ids(&self) -> impl Iterator<Item = PlayerId> + use<> {
        (0..self.players.len() as u8).map(PlayerId)
    }
    pub fn enemies(&self, a: PlayerId, b: PlayerId) -> bool {
        self.player(a).team != self.player(b).team
    }
    /// May `p` see this unit, now?
    pub fn sees(&self, p: PlayerId, u: &Unit) -> bool {
        u.player == p || u.seen_by & p.bit() != 0
    }
    /// Has `p` a finished one of these?
    pub fn has(&self, p: PlayerId, kind: KindId) -> bool {
        self.units.iter().any(|(_, u)| u.player == p && u.kind == kind && u.finished() && u.gone.is_none())
    }
    pub fn has_all(&self, p: PlayerId, kinds: &[KindId]) -> bool {
        kinds.iter().all(|k| self.has(p, *k))
    }
    /// From edge to edge, 0 when they touch. Buildings count as squares.
    pub fn gap(&self, rules: &Rules, a: &Unit, b: &Unit) -> i32 {
        gap(rules, a, b)
    }
    /// Is this player's order this one's? For lanes that go through `now`: dead ids and strangers' units are left out, and a
    /// unit named twice counts once (a teardown of the same house twice would pay twice).
    pub fn own(&self, c: &Command) -> Vec<UnitId> {
        let mut seen = std::collections::BTreeSet::new();
        c.units
            .iter()
            .copied()
            .filter(|id| self.units.get(*id).is_some_and(|u| u.player == c.by && u.gone.is_none()))
            .filter(|id| seen.insert(*id))
            .collect()
    }
    /// Those whose middle is within `radius` (plus their own radius) of `at`; on the map only; in the order of ids.
    pub fn around(&self, at: Pos, radius: i32) -> Vec<UnitId> {
        let g = &self.grid;
        let mut found = Vec::new();
        if g.wide == 0 {
            return found;
        }
        let rows = g.squares.len() / g.wide;
        // The largest radius is that of a main building: two tiles.
        let far = radius + 3 * ONE;
        let span = |v: i32, most: usize| (((v - far) / SQUARE).max(0) as usize, (((v + far) / SQUARE).max(0) as usize).min(most - 1));
        let ((x0, x1), (y0, y1)) = (span(at.x, g.wide), span(at.y, rows));
        for y in y0..=y1 {
            for x in x0..=x1 {
                for (id, p, r) in &g.squares[y * g.wide + x] {
                    let most = i64::from(radius + r);
                    if p.dist2(at) <= most * most {
                        found.push(*id);
                    }
                }
            }
        }
        found.sort_unstable();
        found
    }
    pub fn sort_grid(&mut self) {
        let wide = usize::from(self.map.wide).div_ceil(4).max(1);
        let high = usize::from(self.map.high).div_ceil(4).max(1);
        let mut g = std::mem::take(&mut self.grid);
        if g.wide != wide || g.squares.len() != wide * high {
            g = Grid { wide, squares: vec![Vec::new(); wide * high] };
        }
        g.squares.iter_mut().for_each(Vec::clear);
        for (id, u) in self.units.iter() {
            if u.here() {
                let (x, y) = ((u.at.x / SQUARE).clamp(0, wide as i32 - 1), (u.at.y / SQUARE).clamp(0, high as i32 - 1));
                g.squares[y as usize * wide + x as usize].push((id, u.at, u.radius));
            }
        }
        self.grid = g;
    }
}

/// The `at` tile of a building from its true middle; the reverse of [`middle_of`].
pub fn tile_of_middle(middle: Pos, size: (u8, u8)) -> Tile {
    let back = |v: i32, n: u8| ((v - i32::from(n) * ONE / 2) / ONE + i32::from(n) / 2).clamp(0, 255) as u8;
    Tile::new(back(middle.x, size.0), back(middle.y, size.1))
}

/// From edge to edge, never below 0. Buildings are squares, others circles.
pub fn gap(rules: &Rules, a: &Unit, b: &Unit) -> i32 {
    let half = |u: &Unit| match rules.kind(u.kind).size {
        Some((w, h)) => (i32::from(w) * ONE / 2, i32::from(h) * ONE / 2, 0),
        None => (0, 0, rules.kind(u.kind).radius),
    };
    let ((ax, ay, ar), (bx, by, br)) = (half(a), half(b));
    let dx = ((a.at.x - b.at.x).abs() - ax - bx).max(0);
    let dy = ((a.at.y - b.at.y).abs() - ay - by).max(0);
    (Pos::default().dist(Pos { x: dx, y: dy }) - ar - br).max(0)
}
