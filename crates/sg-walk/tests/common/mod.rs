//! Small maps and a clock for the tests.
#![allow(dead_code)]

use sg_contract::*;

/// Free land, 48 x 48, two players.
pub fn field() -> (World, Rules) {
    let mut w = World {
        seed: 7,
        map: Map::new(48, 48),
        players: vec![Player::default(), Player { team: 1, ..Player::default() }],
        ..World::default()
    };
    w.map.changes = 1;
    let mut rules = sg_rules::rules();
    for (key, holds) in [("boxcar", 8), ("lantern", 4)] {
        let id = rules.named(key);
        rules.kinds[usize::from(id.0)].holds = holds;
    }
    (w, rules)
}
/// The east half is one level up; the only way there is a ramp of this many tiles.
pub fn terrace(wide: u8) -> (World, Rules) {
    let (mut w, rules) = field();
    for t in w.map.tiles().collect::<Vec<_>>() {
        w.map[t].level = u8::from(t.x >= 24);
        w.map[t].ramp = t.x == 23 && t.y >= 22 && t.y < 22 + wide;
    }
    (w, rules)
}
pub fn put(w: &mut World, rules: &Rules, key: &str, at: Pos) -> UnitId {
    w.put(rules, NewUnit::of(rules.named(key), PlayerId(0), at))
}
pub fn at(x: i32, y: i32) -> Pos {
    Pos { x: x * ONE / 10, y: y * ONE / 10 }
}
pub fn send(w: &mut World, id: UnitId, go: Go) {
    if let Some(u) = w.units.get_mut(id) {
        u.go = go;
    }
}
pub fn run(w: &mut World, rules: &Rules, ticks: u32) -> Vec<Event> {
    let mut out = Vec::new();
    for _ in 0..ticks {
        w.begin();
        sg_walk::step(w, rules, &mut out);
        w.end(rules);
        for (id, u) in w.units.iter() {
            let k = rules.kind(u.kind);
            if u.here() && k.size.is_none() {
                assert!(w.map.open_to(u.at.tile(), k.moves), "tick {}: {id:?} {} stands in a wall at {:?}", w.tick, k.key, u.at);
            }
        }
    }
    out
}
/// The deepest overlap of two who stand, in hundredths of the room they need.
pub fn overlap(w: &World, rules: &Rules) -> i32 {
    let all: Vec<&Unit> = w.units.iter().map(|r| r.1).filter(|u| u.here() && rules.kind(u.kind).size.is_none()).collect();
    let mut most = 0;
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            if rules.kind(a.kind).flies == rules.kind(b.kind).flies {
                let room = a.radius + b.radius;
                most = most.max((room - a.at.dist(b.at)) * 100 / room);
            }
        }
    }
    most
}
