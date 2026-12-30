//! Ways and places: where to build, where to wait, where to settle next.

use crate::eyes::{Eyes, near};
use sg_contract::*;

/// So many tiles stay free round salt and vents.
const FIELD_ROOM: i32 = 3;
/// At most so many places are shown to `may_build` in one thought.
const TRIES: usize = 24;
/// A field belongs to the main building within this distance, in tiles.
pub const NEAR_MAIN: i32 = 10;

/// How far every tile is on foot from one place, in tiles.
pub struct Ways {
    steps: Vec<u16>,
}
impl Ways {
    /// At most `far` steps, from the free tiles round `from`.
    pub fn from(map: &Map, from: Pos, far: u16) -> Ways {
        let mut steps = vec![u16::MAX; map.cells.len()];
        let mut line = Vec::new();
        let (cx, cy) = (from.x / ONE, from.y / ONE);
        // A main building covers the middle: begin outside it.
        for ring in 0..=4 {
            for y in cy - ring..=cy + ring {
                for x in cx - ring..=cx + ring {
                    if let Some(t) = map.at(x, y)
                        && map.walkable(t)
                        && steps[map.nr(t)] == u16::MAX
                    {
                        steps[map.nr(t)] = 0;
                        line.push(t);
                    }
                }
            }
            if !line.is_empty() && ring >= 2 {
                break;
            }
        }
        let mut next = 0;
        while let Some(&t) = line.get(next) {
            next += 1;
            let n = steps[map.nr(t)] + 1;
            if n > far {
                continue;
            }
            for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                if let Some(to) = map.at(i32::from(t.x) + dx, i32::from(t.y) + dy)
                    && steps[map.nr(to)] == u16::MAX
                    && map.joined(t, to)
                {
                    steps[map.nr(to)] = n;
                    line.push(to);
                }
            }
        }
        Ways { steps }
    }
    pub fn far(&self, map: &Map, t: Tile) -> Option<u16> {
        map.holds(t).then(|| self.steps.get(map.nr(t)).copied()).flatten().filter(|n| *n != u16::MAX)
    }
    /// The tile on the way from `start` that is still `left` steps from the goal; `start` itself when it is nearer.
    pub fn on_the_way(&self, map: &Map, start: Pos, left: u16) -> Option<Pos> {
        let (cx, cy) = (start.x / ONE, start.y / ONE);
        let round = (cy - 4..=cy + 4).flat_map(|y| (cx - 4..=cx + 4).map(move |x| (x, y)));
        let mut at = round.filter_map(|(x, y)| map.at(x, y)).filter(|t| self.far(map, *t).is_some()).min_by_key(|t| self.far(map, *t))?;
        while let Some(n) = self.far(map, at)
            && n > left
        {
            let beside = [(1, 0), (0, 1), (-1, 0), (0, -1)].into_iter().filter_map(|(dx, dy)| map.at(i32::from(at.x) + dx, i32::from(at.y) + dy));
            at = beside.filter(|t| map.joined(at, *t) && self.far(map, *t).is_some_and(|m| m < n)).min_by_key(|t| self.far(map, *t))?;
        }
        Some(at.middle())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Halls and pools: close by, with lanes between them.
    Work,
    /// Bunks, kelp, lamps: behind.
    Room,
    /// Towers: before the base.
    Tower,
    /// Where it makes the most new wet ground.
    Spire,
}

/// A free place for a building near a main building.
pub fn place(e: &Eyes, mind: &Mind, kind: KindId, near_to: Pos, purpose: Purpose) -> Option<Tile> {
    let k = e.rules.kind(kind);
    let size = k.size?;
    let map = &e.w.map;
    let far = if purpose == Purpose::Spire { 20 } else { 17 };
    let ways = Ways::from(map, near_to, far);
    let level = map.get(near_to.tile()).map_or(0, |c| c.level);
    let front = mind.post.unwrap_or_else(|| e.foe_home());
    let fields: Vec<Pos> = e.w.fields.iter().filter(|(_, f)| f.left > 0 && near(f.middle(), near_to, 26)).map(|(_, f)| f.middle()).collect();
    let springs: Vec<Pos> = e.buildings().filter(|(_, u)| e.kind(u).wets > 0).map(|(_, u)| u.at).collect();
    let planned: Vec<(Pos, i32)> = planned(e);
    let mut dice = e.w.dice(Stream::Mind, 100 + u32::from(e.me.0));
    let mut found: Vec<(i32, Tile)> = Vec::new();
    let c = near_to.tile();
    let span = i32::from(far);
    for y in i32::from(c.y) - span..=i32::from(c.y) + span {
        for x in i32::from(c.x) - span..=i32::from(c.x) + span {
            let Some(t) = map.at(x, y) else { continue };
            let Some(steps) = ways.far(map, t).map(i32::from) else { continue };
            if mind.avoid.iter().any(|a| a.0 == t && a.1 > e.now) || !fits(map, t, size, level, purpose, k.needs_wet) {
                continue;
            }
            let at = middle_of(t, size);
            let half = i32::from(size.0.max(size.1)) * ONE / 2;
            if fields.iter().any(|f| f.dist(at) < half + FIELD_ROOM * ONE) || planned.iter().any(|p| p.0.dist(at) < half + p.1 + ONE) {
                continue;
            }
            let to_front = at.dist(front) / ONE;
            let score = match purpose {
                Purpose::Work => (steps - 6).abs() * 4,
                Purpose::Room => steps * 3 - to_front * 2,
                // Within reach of the base's own people, not alone at the front.
                Purpose::Tower => to_front * 4 + (steps - 7).abs() * 3,
                Purpose::Spire => {
                    if springs.iter().any(|s| near(*s, at, 4)) {
                        continue;
                    }
                    -dry_round(map, t, k.wets) * 2 + to_front
                }
            };
            found.push((score + dice.between(0, 9), t));
        }
    }
    // Ties as the own start sees the map: a tile and its half-turn twin tie by construction, and the lower tile would
    // win every such tie for the north-west player and for the south-east one alike.
    found.sort_by_key(|f| (f.0, own_view(e, f.1)));
    found.into_iter().take(TRIES).map(|f| f.1).find(|t| sg_base::may_build(e.w, e.rules, e.me, kind, *t).is_ok())
}
/// The tile as the own start sees it. The start in the south-east is seen with the map turned half round, so a
/// half turn of the map sorts the ties of both players the same way. The start is the map's, not the main building
/// now standing: a mobile main may have moved across the middle.
fn own_view(e: &Eyes, t: Tile) -> Tile {
    let map = &e.w.map;
    let start = map.starts[usize::from(e.me.0)];
    if i32::from(start.x) + i32::from(start.y) > (i32::from(map.wide) + i32::from(map.high)) / 2 {
        Tile::new(map.wide - 1 - t.x, map.high - 1 - t.y)
    } else {
        t
    }
}
/// Places its workers are already walking to: middle and half the size.
fn planned(e: &Eyes) -> Vec<(Pos, i32)> {
    let orders = e.workers().flat_map(|(_, u)| &u.orders);
    let sites = orders.filter_map(|o| if let Order::Build(k, t) = o { e.rules.kinds.get(usize::from(k.0))?.size.map(|s| (*t, s)) } else { None });
    sites.map(|(t, s)| (middle_of(t, s), i32::from(s.0.max(s.1)) * ONE / 2)).collect()
}
fn fits(map: &Map, at: Tile, size: (u8, u8), level: u8, purpose: Purpose, wet: bool) -> bool {
    let good = |x: i32, y: i32, inside: bool| {
        map.at(x, y).and_then(|t| map.get(t)).is_some_and(|c| {
            !c.blocked && c.ground == Ground::Land && c.level == level && (!inside || (!c.keep_free && !c.ramp && (!wet || c.wet)))
        })
    };
    if !footprint(at, size).all(|(x, y)| good(x, y, true)) {
        return false;
    }
    // A lane round it, so that nobody is walled in. Small things may stand close.
    size.0 < 2 || purpose == Purpose::Tower || footprint(at, (size.0 + 2, size.1 + 2)).all(|(x, y)| good(x, y, false))
}
fn dry_round(map: &Map, at: Tile, tiles: i32) -> i32 {
    let mut n = 0;
    for y in -tiles..=tiles {
        for x in -tiles..=tiles {
            let cell = map.at(i32::from(at.x) + x, i32::from(at.y) + y).and_then(|t| map.get(t));
            n += i32::from(x * x + y * y <= tiles * tiles && cell.is_some_and(|c| !c.wet && !c.blocked && c.ground == Ground::Land));
        }
    }
    n
}

/// Is there a main building of its own, standing or planned, near there?
pub fn settled(e: &Eyes, at: Pos) -> bool {
    e.mine.iter().any(|(_, u)| e.kind(u).main && near(u.at, at, NEAR_MAIN + 1))
}

/// Where to put the next main building: beside salt that nobody has.
pub fn new_home(e: &Eyes, mind: &Mind, main: KindId) -> Option<Tile> {
    let size = e.rules.kind(main).size?;
    let map = &e.w.map;
    let foes = e.foe_buildings();
    let taken = planned(e);
    let salt: Vec<Pos> = e.fields().filter(|(_, f)| f.good == Good::Salt).map(|(_, f)| f.middle()).collect();
    let free = |p: &&Pos| !settled(e, **p) && !foes.iter().any(|f| near(f.0, **p, 12)) && !taken.iter().any(|t| near(t.0, **p, NEAR_MAIN));
    let ways = Ways::from(map, e.home, u16::MAX - 1);
    let foe = e.foe_home();
    // Each crystal speaks for its neighbours; the way counts, and safety a little.
    let steps = |p: Pos| {
        let t = p.tile();
        let round = (-2..=2).flat_map(|y| (-2..=2).map(move |x| (x, y)));
        round.filter_map(|(x, y)| map.at(i32::from(t.x) + x, i32::from(t.y) + y)).filter_map(|t| ways.far(map, t)).min()
    };
    let mut groups: Vec<(i32, Vec<Pos>)> = Vec::new();
    for p in salt.iter().filter(free) {
        if groups.iter().any(|g| g.1.iter().any(|q| near(*p, *q, 5))) {
            continue;
        }
        let round: Vec<Pos> = salt.iter().filter(|q| near(**q, *p, 9)).copied().collect();
        let Some(way) = steps(*p) else { continue };
        if round.len() < 3 {
            continue;
        }
        groups.push((i32::from(way) * 2 - p.dist(foe) / ONE - round.len().min(8) as i32 * 2, round));
    }
    groups.sort_by_key(|g| g.0);
    for (_, salt) in groups.into_iter().take(4) {
        let n = salt.len() as i32;
        let mid = Pos { x: salt.iter().map(|p| p.x / n).sum(), y: salt.iter().map(|p| p.y / n).sum() };
        let c = mid.tile();
        let mut found: Vec<(i32, Tile)> = Vec::new();
        for y in -9..=9 {
            for x in -9..=9 {
                let Some(t) = map.at(i32::from(c.x) + x, i32::from(c.y) + y) else { continue };
                if ways.far(map, t).is_none() || mind.avoid.iter().any(|a| a.0 == t && a.1 > e.now) {
                    continue;
                }
                let at = middle_of(t, size);
                let nearest = salt.iter().map(|p| p.dist(at)).min().unwrap_or(0);
                let open = footprint(t, size).all(|(x, y)| map.at(x, y).is_some_and(|t| map.walkable(t) && map[t].ground == Ground::Land));
                if nearest < 4 * ONE || !open {
                    continue;
                }
                found.push((salt.iter().map(|p| p.dist(at) / 64).sum::<i32>() / n, t));
            }
        }
        found.sort_by_key(|f| (f.0, f.1));
        if let Some(t) = found.iter().take(4 * TRIES).map(|f| f.1).find(|t| sg_base::may_build(e.w, e.rules, e.me, main, *t).is_ok()) {
            return Some(t);
        }
    }
    None
}

/// Salt that nobody has and that was only seen from afar: the ground round it is still dark.
pub fn half_seen(e: &Eyes, mind: &Mind) -> Option<Pos> {
    let map = &e.w.map;
    let foes = e.foe_buildings();
    let dark = |p: Pos| {
        let t = p.tile();
        let round = (-7..=7i32).step_by(2).flat_map(|y| (-7..=7i32).step_by(2).map(move |x| (x, y)));
        round.filter_map(|(x, y)| map.at(i32::from(t.x) + x, i32::from(t.y) + y)).filter(|t| !e.knows(*t)).count() > 3
    };
    let shut = |p: Pos| mind.avoid.iter().any(|a| near(a.0.middle(), p, 4) && a.1 > e.now);
    let salt = e.fields().filter(|(_, f)| f.good == Good::Salt).map(|(_, f)| f.middle());
    salt.filter(|p| !settled(e, *p) && !shut(*p) && !foes.iter().any(|f| near(f.0, *p, 12)) && dark(*p)).min_by_key(|p| p.dist2(e.home))
}

/// A vent it has found, near a main building of its own, that nobody uses.
pub fn vent(e: &Eyes, mind: &Mind, kind: KindId) -> Option<Tile> {
    let taken = planned(e);
    let free = e.fields().map(|f| f.1).filter(|f| f.good == Good::Glow && f.used_by.is_none_or(|u| e.w.units.get(u).is_none()));
    let ours = free.filter(|f| e.mains.iter().any(|(_, m)| near(m.at, f.middle(), NEAR_MAIN + 1)));
    let open = ours.filter(|f| !taken.iter().any(|t| near(t.0, f.middle(), 1)) && !mind.avoid.iter().any(|a| a.0 == f.at && a.1 > e.now));
    let mut open: Vec<&Field> = open.collect();
    open.sort_by_key(|f| f.middle().dist2(e.home));
    open.into_iter().map(|f| f.at).find(|t| sg_base::may_build(e.w, e.rules, e.me, kind, *t).is_ok())
}

/// The next place somebody should go and look at.
pub fn dark(e: &Eyes, mind: &Mind, from: Pos, flies: bool) -> Option<Pos> {
    let map = &e.w.map;
    let shut = |t: Tile| mind.avoid.iter().any(|a| a.0 == t && a.1 > e.now);
    // First round the own base, then where the others began, then everywhere.
    let mut spots: Vec<(i32, Tile)> = Vec::new();
    for y in (4..i32::from(map.high)).step_by(8) {
        for x in (4..i32::from(map.wide)).step_by(8) {
            let round = [(0, 0), (2, 0), (0, 2), (-2, 0), (0, -2)];
            let open = round.into_iter().filter_map(|(dx, dy)| map.at(x + dx, y + dy)).find(|t| flies || map.walkable(*t));
            if let Some(t) = open
                && !e.knows(t)
                && !shut(t)
            {
                let far = t.middle().dist(from) / ONE;
                let home = t.middle().dist(e.home) / ONE;
                spots.push((if home < 26 { far } else { 100 + far }, t));
            }
        }
    }
    for t in &map.starts {
        if !e.knows(*t) && !shut(*t) {
            spots.push((60 + t.middle().dist(from) / (4 * ONE), *t));
        }
    }
    spots.into_iter().min().map(|s| s.1.middle())
}
