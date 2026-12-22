//! Two groups on flat ground, to see which is worth more. That is how the balance is tuned.

use crate::{tally::price, tricks::tricks};
use sg_contract::*;

/// What one Glow is worth in Salt, in percent: it comes in more slowly.
pub const GLOW: i32 = 150;
/// So long at most, seconds.
const LONG: u32 = 150;
/// How far apart they begin, in tiles.
const APART: i32 = 16;
const SIDE: (u8, u8) = (64, 44);

/// "10 rivet", "4 rivet, 2 dozer".
pub type Group = Vec<(u32, KindId)>;

#[derive(Clone, Debug)]
pub struct Result {
    /// 0, 1, or nobody.
    pub winner: Option<usize>,
    /// Value left of what they began with, in percent, health counted.
    pub left: [i32; 2],
    /// Who is still there.
    pub alive: [Vec<(KindId, u32)>; 2],
    pub ticks: u32,
}
impl Result {
    /// From -100, the second one unhurt, to 100, the first one unhurt.
    pub fn score(&self) -> i32 {
        self.left[0] - self.left[1]
    }
}

pub fn read(rules: &Rules, text: &str) -> std::result::Result<Group, String> {
    let mut group = Vec::new();
    for part in text.split([',', '+']).map(str::trim).filter(|p| !p.is_empty()) {
        let (much, key) = part.split_once(' ').map_or((1, part), |(n, key)| (n.parse().unwrap_or(0), key.trim()));
        let kind = rules.ids().find(|k| rules.kind(*k).key == key && rules.kind(*k).size.is_none());
        match kind {
            Some(kind) if (1..=200).contains(&much) => group.push((much, kind)),
            _ => return Err(format!("not a group: '{part}', say for instance '10 rivet, 2 dozer'")),
        }
    }
    if group.is_empty() { Err("nobody".into()) } else { Ok(group) }
}
/// Price in Salt, times ten.
pub fn worth(rules: &Rules, kind: KindId) -> i32 {
    let (salt, glow) = price(rules, kind);
    ((salt * 100 + glow * GLOW) / 10).max(1)
}
/// Can be sent into a duel.
pub fn fights(k: &Kind) -> bool {
    !k.worker && k.size.is_none() && !k.weapons.is_empty()
}
/// How many of each cost the same, or nearly: groups of 600 to 2400 Salt.
pub fn fair(rules: &Rules, a: KindId, b: KindId) -> (u32, u32) {
    let (pa, pb) = (worth(rules, a), worth(rules, b));
    let mut best = (i32::MAX, (1, 1));
    for n in 1..=40 {
        let m = ((n * pa + pb / 2) / pb).max(1);
        let (ca, cb) = (n * pa, m * pb);
        // A difference counts in thousandths; groups that are too small or too large are worse than a small difference.
        let much = ca.max(cb);
        let off = (ca - cb).abs() * 1000 / much + (6000 - much).max(0) / 50 + (much - 24_000).max(0) / 50 + (m - 40).max(0) * 10;
        if off < best.0 {
            best = (off, (n as u32, m as u32));
        }
    }
    best.1
}

/// A world with two groups that see each other. `learnt`: levels of all upgrades both have.
pub fn field(rules: &Rules, groups: [&Group; 2], seed: u64, learnt: u8) -> World {
    let mut w = World { seed, level: "arena".into(), map: Map::new(SIDE.0, SIDE.1), ..World::default() };
    w.tide = Tide { high: false, turns: u32::MAX, ..Tide::default() };
    w.map.starts = vec![Tile::new(8, SIDE.1 / 2), Tile::new(SIDE.0 - 8, SIDE.1 / 2)];
    for (nr, g) in groups.iter().enumerate() {
        let people = g.first().map(|g| rules.kind(g.1).people).unwrap_or_default();
        w.players.push(Player {
            people,
            team: nr as u8,
            focus: Focus::Edge,
            learnt: rules.upgrades.iter().map(|u| u.levels.min(learnt)).collect(),
            ..Player::default()
        });
        w.known.push(Known { tiles: vec![2; w.map.cells.len()], ..Known::default() });
        w.income.push(Income::default());
        w.minds.push(Mind::default());
    }
    for (nr, g) in groups.iter().enumerate() {
        let right = nr == 1;
        let front = i32::from(SIDE.0) * ONE / 2 + if right { APART } else { -APART } * ONE / 2;
        let ahead = if right { -ONE } else { ONE };
        // The far-reaching behind.
        let mut all: Vec<KindId> = g.iter().flat_map(|(n, k)| (0..*n).map(|_| *k)).collect();
        all.sort_by_key(|k| (rules.kind(*k).weapons.iter().map(|x| x.reach).max(), *k));
        let (mut x, mut y, mut wide) = (0, 0, 0);
        for kind in all {
            let r = rules.kind(kind).radius;
            let at = Pos { x: front - ahead.signum() * (x + r), y: i32::from(SIDE.1) * ONE / 2 + y };
            let id = w.put(rules, NewUnit { face: Pos { x: ahead, y: 0 }, ..NewUnit::of(kind, PlayerId(nr as u8), at) });
            if let Some(u) = w.units.get_mut(id) {
                u.orders.push(Order::AttackMove(Pos { x: front + ahead * APART, y: at.y }));
                u.clip = Clip::Idle;
            }
            wide = wide.max(2 * r + ONE / 4);
            // From the middle outwards: 0, 1, -1, 2, -2 ... rows of nine tiles.
            y = if y > 0 { -y } else { -y + 2 * r + ONE / 6 };
            if y > 5 * ONE {
                (x, y, wide) = (x + wide, 0, 0);
            }
        }
    }
    w
}

pub fn fight(rules: &Rules, groups: [&Group; 2], seed: u64, learnt: u8, mut each: impl FnMut(&World, &[Event])) -> Result {
    let mut w = field(rules, groups, seed, learnt);
    let start = value(&w, rules);
    while w.tick < secs(LONG) && w.over.is_none() {
        for by in w.player_ids() {
            let mut said = Vec::new();
            tricks(&w, rules, by, &mut said);
            w.queue.extend(said);
        }
        let events = crate::step(&mut w, rules);
        each(&w, &events);
    }
    let now = value(&w, rules);
    let left = [0, 1].map(|i| (now[i] * 100 / start[i].max(1)) as i32);
    let alive = [0, 1].map(|i| {
        let mut all: Vec<(KindId, u32)> = Vec::new();
        for (_, u) in w.units.iter().filter(|(_, u)| u.player.0 == i && u.image_until.is_none()) {
            match all.iter_mut().find(|a| a.0 == u.kind) {
                Some(a) => a.1 += 1,
                None => all.push((u.kind, 1)),
            }
        }
        all
    });
    let winner = match (now[0] > 0, now[1] > 0) {
        (true, false) => Some(0),
        (false, true) => Some(1),
        _ => None,
    };
    Result { winner, left, alive, ticks: w.tick }
}
/// Of each side: price times health.
fn value(w: &World, rules: &Rules) -> [i64; 2] {
    let mut sums = [0; 2];
    for (_, u) in w.units.iter().filter(|(_, u)| u.gone.is_none() && u.image_until.is_none()) {
        if let Some(s) = sums.get_mut(usize::from(u.player.0)) {
            let most = i64::from(rules.most_hp(u).max(1) + rules.kind(u.kind).shield);
            *s += i64::from(worth(rules, u.kind)) * i64::from((u.hp + u.shield).max(1)) / most;
        }
    }
    sums
}
