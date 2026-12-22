//! Changes a fresh world before its first tick. Everything finds the nearest free place by itself, so a change of a map does not break it.

use crate::FOE;
use sg_contract::*;

/// Old wreckage does not rust away while the story still needs it: it counts as fallen half an hour from now.
const LASTS: u32 = secs(30 * 60);
/// Looks so many tiles round for a free place.
const AROUND: i32 = 14;

pub struct Stage<'a> {
    pub w: &'a mut World,
    pub rules: &'a Rules,
    /// Names given to units; several may have the same.
    cast: Vec<(String, UnitId)>,
}
/// Those who stay at home when a wave goes out.
pub(crate) const GUARD: &str = "guard";

impl Stage<'_> {
    pub(crate) fn set(w: &mut World, rules: &Rules, stage: fn(&mut Stage)) -> Vec<(String, UnitId)> {
        for (_, x) in w.wrecks.iter_mut() {
            x.since = LASTS;
        }
        let mut s = Stage { w, rules, cast: Vec::new() };
        stage(&mut s);
        let cast = s.cast;
        for p in w.player_ids() {
            let mine = w.units.iter().filter(|(_, u)| u.player == p).map(|(_, u)| rules.kind(u.kind));
            let (used, room) = mine.fold((0, 0), |a, k| (a.0 + k.room, a.1 + k.gives_room));
            let p = w.player_mut(p);
            (p.room_used, p.room) = (used, room.min(200));
        }
        w.sort_grid();
        cast
    }
    pub fn goods(&mut self, by: PlayerId, salt: i32, glow: i32) {
        let p = self.w.player_mut(by);
        (p.salt, p.glow) = (salt, glow);
    }
    /// The opponent does nothing by itself; only waves come.
    pub fn asleep(&mut self) {
        self.w.player_mut(FOE).computer = None;
    }
    /// Only main buildings and workers stay: what else a mission map has may change, and the story brings its own.
    pub fn bare(&mut self) {
        let extra = |u: &Unit| !self.rules.kind(u.kind).main && !self.rules.kind(u.kind).worker;
        let houses = self.w.units.iter().filter(|(_, u)| extra(u)).filter_map(|(_, u)| Some((u.at, self.rules.kind(u.kind).size?)));
        for (at, size) in houses.collect::<Vec<_>>() {
            self.w.block(at, size, false);
        }
        self.w.units.retain(|_, u| !extra(u));
    }
    /// Dry, low ground in a circle, whatever was there: the story needs an island where the map may have a rock.
    pub fn island(&mut self, at: (u8, u8), tiles: i32) {
        let middle = Tile::new(at.0, at.1).middle();
        for t in self.near(at).into_iter().filter(|t| t.middle().dist(middle) <= tiles * ONE) {
            self.w.map[t] = Cell::default();
        }
        self.w.map.changes += 1;
    }
    pub fn troop(&mut self, by: PlayerId, who: &[(&str, usize)], at: (u8, u8)) -> Vec<UnitId> {
        let mut ids = Vec::new();
        for (key, n) in who {
            let kind = self.rules.named(key);
            for _ in 0..*n {
                let Some(t) = self.spot(kind, at) else { continue };
                ids.push(self.put(kind, by, t.middle()));
            }
        }
        ids
    }
    pub fn guard(&mut self, by: PlayerId, who: &[(&str, usize)], at: (u8, u8)) {
        for id in self.troop(by, who, at) {
            self.cast.push((GUARD.into(), id));
        }
    }
    pub fn hero(&mut self, name: &str, by: PlayerId, key: &str, at: (u8, u8)) {
        for id in self.troop(by, &[(key, 1)], at) {
            self.cast.push((name.into(), id));
        }
    }
    pub fn building(&mut self, by: PlayerId, key: &str, at: (u8, u8)) {
        let kind = self.rules.named(key);
        let size = self.rules.kind(kind).size.unwrap_or((1, 1));
        let mut tiles = self.near(at);
        tiles.retain(|t| self.room_for(*t, size));
        if let Some(t) = tiles.first() {
            self.put(kind, by, middle_of(*t, size));
        }
    }
    /// What the Vitrine have on the map `m3vit`, with one Mirror at home and two on the shelf where no way leads up:
    /// if the only one broke, nobody could ever get there again.
    pub fn vitrine_home(&mut self) {
        let home = [("heliostat", (10, 49)), ("heliostat", (14, 48)), ("kiln", (22, 62)), ("crucible", (19, 49))];
        for (key, at) in home.into_iter().chain([("mirror", (22, 57)), ("mirror", (21, 21)), ("mirror", (18, 21))]) {
            self.building(crate::ME, key, at);
        }
    }
    /// A machine that fell here long ago.
    pub fn wreck(&mut self, key: &str, at: (u8, u8)) {
        let kind = self.rules.named(key);
        let Some(t) = self.spot(kind, at) else { return };
        let k = self.rules.kind(kind);
        let row = Wreck {
            kind,
            player: crate::ME,
            at: t.middle(),
            face: Pos { x: ONE, y: ONE / 2 },
            hp: k.hp / 2,
            salt: k.salt / 2,
            since: LASTS,
            started: 0,
            by: None,
        };
        self.w.wrecks.add(row);
    }

    fn put(&mut self, kind: KindId, by: PlayerId, at: Pos) -> UnitId {
        let id = self.w.put(self.rules, NewUnit::of(kind, by, at));
        if let Some(u) = self.w.units.get_mut(id) {
            u.clip = Clip::Idle;
        }
        id
    }
    /// Tiles round a place, the nearest first.
    fn near(&self, at: (u8, u8)) -> Vec<Tile> {
        let from = Tile::new(at.0, at.1);
        let (x, y) = (i32::from(at.0), i32::from(at.1));
        let square = (-AROUND..=AROUND).flat_map(|dy| (-AROUND..=AROUND).map(move |dx| (dx, dy)));
        let mut tiles: Vec<Tile> = square.filter_map(|(dx, dy)| self.w.map.at(x + dx, y + dy)).collect();
        tiles.sort_by_key(|t| t.middle().dist2(from.middle()));
        tiles
    }
    fn spot(&self, kind: KindId, at: (u8, u8)) -> Option<Tile> {
        let k = self.rules.kind(kind);
        // On foot nobody is put on a patch he could never leave, unless the story asks for just that patch.
        let level = self.w.map.get(Tile::new(at.0, at.1)).map(|c| c.level);
        let free = |t: &Tile| {
            let mid = t.middle();
            let level = k.flies || self.w.map.get(*t).map(|c| c.level) == level;
            let units = self.w.units.iter().filter(|(_, u)| self.rules.kind(u.kind).size.is_none());
            let alone =
                units.map(|(_, u)| (u.at, u.radius)).chain(self.w.wrecks.iter().map(|(_, x)| (x.at, self.rules.kind(x.kind).radius)));
            level && self.w.map.open_to(*t, k.moves) && alone.into_iter().all(|(p, r)| p.dist(mid) >= r + k.radius)
        };
        self.near(at).into_iter().find(free)
    }
    /// Even, dry, nobody there, and a way round it.
    fn room_for(&self, t: Tile, size: (u8, u8)) -> bool {
        let map = &self.w.map;
        let Some(level) = map.get(t).map(|c| c.level) else { return false };
        let tiles: Vec<Tile> = footprint(t, size).filter_map(|(x, y)| map.at(x, y)).collect();
        let good = |t: &Tile| {
            let c = &map[*t];
            c.ground == Ground::Land && c.level == level && !c.ramp && !c.keep_free && !c.blocked
        };
        let middle = middle_of(t, size);
        let (half_x, half_y) = (i32::from(size.0) * ONE / 2, i32::from(size.1) * ONE / 2);
        let apart = |at: Pos, r: i32| (at.x - middle.x).abs() >= half_x + r || (at.y - middle.y).abs() >= half_y + r;
        let round = footprint(t, (size.0 + 2, size.1 + 2)).filter_map(|(x, y)| map.at(x, y)).all(|t| !map[t].blocked);
        tiles.len() == usize::from(size.0) * usize::from(size.1)
            && tiles.iter().all(good)
            && round
            && self.w.units.iter().all(|(_, u)| apart(u.at, u.radius))
            && self.w.wrecks.iter().all(|(_, x)| apart(x.at, ONE))
            // Vents stay free for pumps.
            && self.w.fields.iter().all(|(_, f)| apart(f.middle(), 2 * ONE))
    }
}
