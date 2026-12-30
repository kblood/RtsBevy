//! What must always be true. `Watch` looks at a game between two ticks and says what is broken, each as "sort: what, where".

use sg_contract::*;
use std::collections::{BTreeMap, BTreeSet};

/// A look every so many ticks is enough.
pub const EVERY: u32 = 10;
/// A shove may put somebody into a wall for a moment, and a dead id is noticed only in the next tick. Longer is wrong.
const GRACE: u32 = secs(2);
/// With somewhere to go, and yet on the same spot.
const STANDS: u32 = secs(40);
const MOST_ORDERS: usize = 64;
const MOST_ROOM: i32 = 200;

#[derive(Default)]
pub struct Watch {
    /// Since when: by sort and unit.
    since: BTreeMap<(&'static str, UnitId), u32>,
    /// Where it was at the last look, and since when.
    spots: BTreeMap<UnitId, (Pos, u32)>,
    /// Room used and given, as it has to come out of the next tick.
    room: Option<(u32, Vec<(i32, i32, i32)>)>,
}

impl Watch {
    /// Before the tick: `base` counts the room at its beginning.
    pub fn before(&mut self, w: &World, rules: &Rules) {
        if (w.tick + 1).is_multiple_of(EVERY) {
            self.room = Some((w.tick + 1, rooms(w, rules)));
        }
    }
    /// After the tick.
    pub fn look(&mut self, w: &World, rules: &Rules) -> Vec<String> {
        let mut bad = Vec::new();
        if !w.tick.is_multiple_of(EVERY) {
            return bad;
        }
        self.players(w, rules, &mut bad);
        let mut now = BTreeSet::new();
        for (id, u) in w.units.iter() {
            if usize::from(u.kind.0) >= rules.kinds.len() || usize::from(u.player.0) >= w.players.len() {
                bad.push(format!("row: unit {} of kind {} and player {}", id.0, u.kind.0, u.player.0));
                continue;
            }
            always(w, rules, id, u, &mut bad);
            lasting(w, rules, id, u, &mut now);
        }
        self.since.retain(|k, _| now.contains(k));
        for k in now {
            let since = *self.since.entry(k).or_insert(w.tick);
            if w.tick - since >= GRACE {
                bad.push(format!("{}: {}", k.0, w.units.get(k.1).map_or_else(String::new, |u| about(w, rules, k.1, u))));
            }
        }
        self.stuck(w, rules, &mut bad);
        houses(w, rules, &mut bad);
        goods(w, &mut bad);
        bad
    }
    fn players(&mut self, w: &World, rules: &Rules, bad: &mut Vec<String>) {
        for (nr, p) in w.players.iter().enumerate() {
            if p.salt < 0 || p.glow < 0 {
                bad.push(format!("money: player {nr} has {} salt and {} glow", p.salt, p.glow));
            }
        }
        if let Some((tick, rooms)) = self.room.take().filter(|r| r.0 == w.tick) {
            let after = self::rooms(w, rules);
            // Ordered or taken back and hatched in the same tick: the two can't be told apart afterwards.
            let asked = |nr: usize| {
                let of_queues = |c: &Command| matches!(c.what, What::Make { .. } | What::Unmake { .. } | What::TearDown);
                w.now.iter().any(|c| usize::from(c.by.0) == nr && of_queues(c))
            };
            for (nr, p) in w.players.iter().enumerate().filter(|(nr, p)| !p.lost && !asked(*nr)) {
                let ((used, room, making), new) = (rooms[nr], after[nr].2);
                // What was ordered, hatched or taken back in this very tick is already booked.
                if p.room != room || p.room_used < used - making || p.room_used > used + new {
                    bad.push(format!("room: player {nr} counts {} of {} at tick {tick}, it is {used} of {room}", p.room_used, p.room));
                }
            }
        }
    }
    fn stuck(&mut self, w: &World, rules: &Rules, bad: &mut Vec<String>) {
        self.spots.retain(|id, _| w.units.get(*id).is_some());
        for (id, u) in w.units.iter() {
            let row = self.spots.entry(id).or_insert((u.at, w.tick));
            let goes = matches!(
                u.order(),
                Some(Order::Move(_) | Order::AttackMove(_) | Order::Build(..) | Order::Board(_) | Order::Harvest(_) | Order::Return)
            ) && u.go != Go::Stay;
            let busy = u.fight.target.is_some() || !u.ails.is_empty() || u.inside.is_some() || rules.kind(u.kind).size.is_some();
            // Whoever builds, digs or burns stands with good reason.
            let works = u.harvest.working || u.harvest.until > w.tick || matches!(u.clip, Clip::Work | Clip::Special);
            if row.0.dist(u.at) > ONE / 2 || !goes || busy || works {
                *row = (u.at, w.tick);
            } else if w.tick - row.1 > STANDS {
                bad.push(format!("stands: {} for {} s, round it {}", about(w, rules, id, u), (w.tick - row.1) / HZ, round(w, rules, u.at)));
            }
        }
    }
}

fn about(w: &World, rules: &Rules, id: UnitId, u: &Unit) -> String {
    let t = u.at.tile();
    let more = match u.inside {
        Some(i) => {
            let host = w.units.get(i).map(|h| format!("{} at {},{} {:?}", rules.kind(h.kind).key, h.at.tile().x, h.at.tile().y, h.gone));
            format!(" inside {}: {host:?}, load {}, home {:?}", i.0, u.harvest.load, u.harvest.home)
        }
        None => String::new(),
    };
    format!(
        "{} {} of player {} at {},{} ({:?}, order {:?}, go {:?}{more})",
        rules.kind(u.kind).key,
        id.0,
        u.player.0,
        t.x,
        t.y,
        u.clip,
        u.order(),
        u.go
    )
}

/// The tiles three each way round a place, rows joined by `/`: `@` the place, `#` a wall, a letter `a`..`d` for a building of
/// that player, a digit for a unit of that player, `.` open ground.
fn round(w: &World, rules: &Rules, at: Pos) -> String {
    let c = at.tile();
    let mut mark: BTreeMap<Tile, char> = BTreeMap::new();
    let alive = |u: &Unit| u.gone.is_none() && u.inside.is_none();
    for (_, u) in w.units.iter().filter(|(_, u)| alive(u)) {
        match rules.kind(u.kind).size {
            Some(size) if !u.rig.packed => {
                for t in w.covered(u.at, size) {
                    mark.insert(t, char::from(b'a' + u.player.0 % 26));
                }
            }
            _ => {
                mark.insert(u.at.tile(), char::from(b'0' + u.player.0 % 10));
            }
        }
    }
    mark.insert(c, '@');
    let mut rows = Vec::new();
    for dy in -3..=3 {
        let mut row = String::new();
        for dx in -3..=3 {
            row.push(match w.map.at(i32::from(c.x) + dx, i32::from(c.y) + dy) {
                None => ' ',
                Some(t) => mark.get(&t).copied().unwrap_or(if w.map[t].blocked { '#' } else { '.' }),
            });
        }
        rows.push(row);
    }
    rows.join("/")
}

/// True at every moment.
fn always(w: &World, rules: &Rules, id: UnitId, u: &Unit, bad: &mut Vec<String>) {
    let k = rules.kind(u.kind);
    let mut say = |sort: &str, what: String| bad.push(format!("{sort}: {}: {what}", about(w, rules, id, u)));
    if u.gone.is_some() {
        say("gone", "still in the table after the tick".into());
    }
    if u.hp > rules.most_hp(u) || u.shield < 0 || u.shield > k.shield {
        say("health", format!("{} of {}, shield {} of {}", u.hp, rules.most_hp(u), u.shield, k.shield));
    }
    if u.energy < 0 || u.energy > k.energy * 10 {
        say("energy", format!("{} of {}", u.energy, k.energy * 10));
    }
    let (wide, high) = (i32::from(w.map.wide) * ONE, i32::from(w.map.high) * ONE);
    if u.at.x < 0 || u.at.y < 0 || u.at.x >= wide || u.at.y >= high {
        say("outside", format!("{:?}", u.at));
    }
    if u.face == Pos::default() || u.aim == Pos::default() {
        say("face", "looks nowhere".into());
    }
    if u.orders.len() > MOST_ORDERS {
        say("orders", format!("{} in a row", u.orders.len()));
    }
    if u.age > 2 {
        say("age", format!("{}", u.age));
    }
}

/// Wrong only when it lasts.
fn lasting(w: &World, rules: &Rules, id: UnitId, u: &Unit, now: &mut BTreeSet<(&'static str, UnitId)>) {
    let k = rules.kind(u.kind);
    let mut say = |sort: &'static str, wrong: bool| {
        if wrong {
            now.insert((sort, id));
        }
    };
    let dead = |x: UnitId| w.units.get(x).is_none();
    let on_foot = k.moves != Moves::Flies && (k.size.is_none() || u.rig.packed);
    say("dead", u.hp <= 0);
    say("wall", on_foot && u.here() && !matches!(u.go, Go::Flung(..)) && !w.map.open_to(u.at.tile(), k.moves));
    say("dead cargo", u.cargo.iter().any(|c| dead(*c)));
    // Busy or moulting, a unit keeps its orders until it is out of it (`fight` leaves them alone meanwhile): rest, not a fault.
    let at_rest = u.brine.moult.is_some() || u.busy_until > w.tick;
    say("dead target", !at_rest && u.fight.target.is_some_and(dead));
    say("dead fusing", u.vit.fusing.as_ref().is_some_and(|f| f.1.iter().any(|p| dead(*p))));
    say(
        "dead order",
        // Who sits inside something carries out its orders when it is out again.
        !at_rest
            && u.inside.is_none()
            && matches!(u.order(), Some(Order::Attack(t) | Order::Follow(t) | Order::Board(t) | Order::Mend(t) | Order::Help(t)) if dead(*t)),
    );
    say("dead swallowed", u.brine.swallowed.is_some_and(|s| dead(s.0)));
    if let Some(host) = u.inside {
        let known = w.units.get(host).is_some_and(|h| {
            h.cargo.contains(&id) || h.brine.swallowed.is_some_and(|s| s.0 == id) || (k.worker && u.harvest.home == Some(host))
        });
        say("inside nobody", !known);
    }
    let twice = u.cargo.iter().enumerate().any(|(i, c)| u.cargo[..i].contains(c));
    let loose = u.cargo.iter().any(|c| w.units.get(*c).is_some_and(|c| c.inside != Some(id)));
    say("cargo", twice || loose);
    let bulk: i32 = u.cargo.iter().filter_map(|c| w.units.get(*c)).map(|c| i32::from(rules.kind(c.kind).bulk)).sum();
    say("too full", bulk > i32::from(k.holds));
}

fn houses(w: &World, rules: &Rules, bad: &mut Vec<String>) {
    let mut taken: BTreeMap<Tile, UnitId> = BTreeMap::new();
    for (id, u) in w.units.iter().filter(|(_, u)| !u.rig.packed) {
        let Some(size) = rules.kinds.get(usize::from(u.kind.0)).and_then(|k| k.size) else { continue };
        for t in w.covered(u.at, size) {
            if let Some(other) = taken.insert(t, id) {
                bad.push(format!("two houses: {} also stands on {},{} like {}", about(w, rules, id, u), t.x, t.y, other.0));
                break;
            }
            if !w.map[t].blocked {
                bad.push(format!("open house: {}: one can walk through {},{}", about(w, rules, id, u), t.x, t.y));
                break;
            }
        }
    }
    for (_, f) in w.fields.iter().filter(|(_, f)| f.good == Good::Salt) {
        if taken.contains_key(&f.at) {
            bad.push(format!("two houses: one stands on the salt at {},{}", f.at.x, f.at.y));
        }
    }
    // A tile that is still blocked by nobody: a wall no one can see.
    let salt: BTreeSet<Tile> = w.fields.iter().filter(|(_, f)| f.good == Good::Salt).map(|(_, f)| f.at).collect();
    if let Some(t) = w.map.tiles().find(|t| w.map[*t].blocked && !taken.contains_key(t) && !salt.contains(t)) {
        bad.push(format!("ghost wall: nothing stands on {},{}", t.x, t.y));
    }
}
fn goods(w: &World, bad: &mut Vec<String>) {
    for (id, f) in w.fields.iter() {
        if f.left < 0 || f.left > f.full {
            bad.push(format!("field: {} has {} of {}", id.0, f.left, f.full));
        }
    }
    if let Some((id, z)) = w.zones.iter().find(|(_, z)| z.until + GRACE < w.tick) {
        bad.push(format!("zone: {} {:?} should have ended at {}", id.0, z.kind, z.until));
    }
    if w.shots.len() > 2000 || w.queue.len() > 5000 || w.units.len() > 2000 {
        bad.push(format!("too many: {} shots, {} commands, {} units", w.shots.len(), w.queue.len(), w.units.len()));
    }
}

/// Room used and given, and how much of the first is still in the making: those alive, no images.
fn rooms(w: &World, rules: &Rules) -> Vec<(i32, i32, i32)> {
    let brood = |kind: KindId| rules.kinds.get(usize::from(kind.0)).map_or(0, |k| k.room * i32::from(k.brood.max(1)));
    let count = |p: PlayerId| {
        let mine = w.units.iter().filter(|(_, u)| u.player == p && u.image_until.is_none() && u.gone.is_none());
        let (alive, room, making) = mine.fold((0, 0, 0), |(alive, room, making), (_, u)| {
            let k = rules.kind(u.kind);
            let queue = u.base.queue.iter().map(|m| if let Making::Unit(kind) = m { brood(*kind) } else { 0 });
            let eggs = u.brine.eggs.iter().map(|e| brood(e.0));
            (alive + k.room, room + if u.finished() { k.gives_room } else { 0 }, making + queue.sum::<i32>() + eggs.sum::<i32>())
        });
        (alive + making, room.min(MOST_ROOM), making)
    };
    w.player_ids().map(count).collect()
}
