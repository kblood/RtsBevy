//! Whole walks on small maps.

use sg_contract::*;

/// Free land, 48 x 48, two players.
fn field() -> (World, Rules) {
    let mut w = World { seed: 7, map: Map::new(48, 48), players: vec![Player::default(), Player { team: 1, ..Player::default() }], ..World::default() };
    w.map.changes = 1;
    let mut rules = sg_rules::rules();
    for (key, holds) in [("boxcar", 8), ("lantern", 4)] {
        let id = rules.named(key);
        rules.kinds[usize::from(id.0)].holds = holds;
    }
    (w, rules)
}
/// The east half is one level up; the only way there is a ramp of this many tiles.
fn terrace(wide: u8) -> (World, Rules) {
    let (mut w, rules) = field();
    for t in w.map.tiles().collect::<Vec<_>>() {
        w.map[t].level = u8::from(t.x >= 24);
        w.map[t].ramp = t.x == 23 && t.y >= 22 && t.y < 22 + wide;
    }
    (w, rules)
}
fn put(w: &mut World, rules: &Rules, key: &str, at: Pos) -> UnitId {
    w.put(rules, NewUnit::of(rules.named(key), PlayerId(0), at))
}
fn at(x: i32, y: i32) -> Pos {
    Pos { x: x * ONE / 10, y: y * ONE / 10 }
}
fn send(w: &mut World, id: UnitId, go: Go) {
    if let Some(u) = w.units.get_mut(id) {
        u.go = go;
    }
}
fn run(w: &mut World, rules: &Rules, ticks: u32) -> Vec<Event> {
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
fn overlap(w: &World, rules: &Rules) -> i32 {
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
fn all_there(w: &World) -> usize {
    w.units.iter().filter(|(_, u)| u.walk.there).count()
}

const MIX: [&str; 6] = ["rivet", "nipper", "dozer", "flint", "skipjack", "bulwark"];

fn march(goals: impl Fn(i32) -> Pos) -> (World, Rules, u32) {
    let (mut w, rules) = terrace(2);
    let ids: Vec<UnitId> = (0..50).map(|i| put(&mut w, &rules, MIX[i as usize % 6], at(40 + 17 * (i % 10), 60 + 20 * (i / 10)))).collect();
    for (i, id) in ids.iter().enumerate() {
        send(&mut w, *id, Go::To(goals(i as i32), ONE / 4));
    }
    let mut ticks = 0;
    while all_there(&w) < 50 && ticks < 1500 {
        run(&mut w, &rules, 20);
        ticks += 20;
    }
    run(&mut w, &rules, 60);
    (w, rules, ticks)
}

#[test]
fn fifty_go_up_a_narrow_ramp_and_line_up() {
    let (w, rules, ticks) = march(|i| at(320 + 18 * (i % 7), 280 + 18 * (i / 7)));
    println!("rows: {ticks} ticks, overlap {} %", overlap(&w, &rules));
    let late: Vec<_> = w.units.iter().filter(|(_, u)| !u.walk.there).map(|(id, u)| (id, u.at, u.walk.clone())).collect();
    assert!(late.is_empty(), "{late:?}");
    assert!(w.units.iter().all(|(_, u)| u.at.x > 24 * ONE));
    assert!(overlap(&w, &rules) <= 8, "overlap {}", overlap(&w, &rules));
}

#[test]
fn fifty_with_one_goal_stand_round_it() {
    let (w, rules, ticks) = march(|_| at(350, 300));
    println!("one goal: {ticks} ticks, overlap {} %", overlap(&w, &rules));
    let late: Vec<_> = w.units.iter().filter(|(_, u)| !u.walk.there).map(|(id, u)| (id, u.at, u.walk.clone())).collect();
    assert!(late.is_empty(), "{late:?}");
    let far = w.units.iter().map(|(_, u)| u.at.dist(at(350, 300))).max().unwrap_or(0);
    println!("farthest: {} hundredths of a tile", far * 100 / ONE);
    assert!(far < 7 * ONE, "the crowd reaches {far}");
    assert!(overlap(&w, &rules) <= 8, "overlap {}", overlap(&w, &rules));
}

#[test]
fn the_same_twice_is_the_same() {
    let end = |w: &World| w.units.iter().map(|(_, u)| (u.at, u.face)).collect::<Vec<_>>();
    // The second time all fields lie on the shelf already.
    let (a, b) = (march(|i| at(320 + i * 3, 100)), march(|i| at(320 + i * 3, 100)));
    assert_eq!(a.2, b.2);
    assert_eq!(end(&a.0), end(&b.0));
}

#[test]
fn ways_and_who_can_go_them() {
    let (mut w, rules) = field();
    for y in 0..48 {
        w.map[Tile::new(24, y)].ground = if y < 24 { Ground::Deep } else { Ground::Rock };
        w.map[Tile::new(36, y)].level = 1;
    }
    let (a, b, c) = (Tile::new(10, 10), Tile::new(30, 40), Tile::new(36, 40));
    assert!(!sg_walk::reachable(&w, a, b, Moves::Foot));
    assert!(sg_walk::reachable(&w, a, b, Moves::Swims));
    assert!(sg_walk::reachable(&w, a, c, Moves::Flies));
    assert!(!sg_walk::reachable(&w, b, c, Moves::Foot));
    assert!(sg_walk::reachable(&w, b, c, Moves::Climbs));
    let long = sg_walk::steps(&w, a, b, Moves::Swims).unwrap_or(0);
    assert!((30..60).contains(&long), "{long}");
    let foot = put(&mut w, &rules, "rivet", at(105, 105));
    let swims = put(&mut w, &rules, "volt", at(105, 125));
    let climbs = put(&mut w, &rules, "kettle", at(305, 405));
    let flies = put(&mut w, &rules, "gull", at(105, 145));
    for id in [foot, swims, flies] {
        send(&mut w, id, Go::To(at(305, 405), 0));
    }
    send(&mut w, climbs, Go::To(at(365, 405), 0));
    run(&mut w, &rules, 700);
    let x = |id: UnitId| w.units.get(id).map_or(0, |u| u.at.x / ONE);
    assert_eq!((x(foot), x(climbs)), (23, 36), "to the shore, and up the cliff");
    assert!(x(swims) >= 29 && x(flies) >= 29);
}

#[test]
fn nobody_is_built_in() {
    let (mut w, rules) = field();
    for i in 0..12 {
        put(&mut w, &rules, "rivet", at(200 + i, 200));
    }
    put(&mut w, &rules, "yard", Pos { x: 20 * ONE, y: 20 * ONE });
    for _ in 0..60 {
        w.begin();
        sg_walk::step(&mut w, &rules, &mut Vec::new());
        w.end(&rules);
    }
    run(&mut w, &rules, 60);
    assert!(overlap(&w, &rules) <= 5, "overlap {}", overlap(&w, &rules));
    let far = w.units.iter().map(|(_, u)| u.at.dist(at(200, 200))).max().unwrap_or(0);
    let places = w.units.iter().map(|(_, u)| (u.at.x * 10 / ONE, u.at.y * 10 / ONE)).collect::<Vec<_>>();
    assert!(far < 5 * ONE, "{places:?}");
}

#[test]
fn in_and_out_of_a_truck() {
    let (mut w, rules) = field();
    let truck = put(&mut w, &rules, "boxcar", at(100, 100));
    let crew: Vec<UnitId> = (0..9).map(|i| put(&mut w, &rules, "rivet", at(60 + 5 * i, 60))).collect();
    for id in &crew {
        if let Some(u) = w.units.get_mut(*id) {
            u.orders = vec![Order::Board(truck)];
        }
    }
    let out = run(&mut w, &rules, 120);
    let inside = |w: &World| crew.iter().filter(|id| w.units.get(**id).is_some_and(|u| u.inside == Some(truck))).count();
    assert_eq!(inside(&w), 8);
    assert!(out.iter().any(|e| matches!(e, Event::Refused { why: Refusal::Room, .. })));
    if let Some(u) = w.units.get_mut(truck) {
        u.orders = vec![Order::Unload(at(300, 300))];
    }
    run(&mut w, &rules, 400);
    assert_eq!(inside(&w), 0);
    assert!(w.units.get(truck).is_some_and(|u| u.orders.is_empty() && u.cargo.is_empty() && u.at.dist(at(300, 300)) < ONE));
    let out = crew.iter().copied().filter(|id| w.units.get(*id).is_some_and(|u| u.at.dist(at(300, 300)) < 4 * ONE)).collect::<Vec<_>>();
    assert_eq!(out.len(), 8);
    // Again, and this time the truck falls.
    for id in &out[..4] {
        if let Some(u) = w.units.get_mut(*id) {
            u.orders = vec![Order::Board(truck)];
        }
    }
    run(&mut w, &rules, 60);
    assert_eq!(inside(&w), 4);
    if let Some(u) = w.units.get_mut(truck) {
        u.gone = Some(Gone::Killed(PlayerId(1)));
    }
    run(&mut w, &rules, 1);
    assert_eq!((inside(&w), w.asks.hurt.len()), (0, 4));
}

#[test]
fn a_wagon_needs_three_tiles() {
    for (wide, gets) in [(2, false), (3, true)] {
        let (mut w, rules) = terrace(wide);
        let yard = put(&mut w, &rules, "yard", at(100, 100));
        if let (Some(size), Some(u)) = (rules.kind(rules.named("yard")).size, w.units.get_mut(yard)) {
            u.rig.packed = true;
            w.block(at(100, 100), size, false);
        }
        send(&mut w, yard, Go::To(at(350, 300), 0));
        run(&mut w, &rules, 900);
        let u = w.units.get(yard).cloned().unwrap_or_default();
        assert_eq!(u.at.x > 24 * ONE, gets, "{wide} tiles: {:?} {:?}", u.at, u.walk);
        assert_eq!(u.at == at(350, 300), gets);
    }
}

#[test]
fn tide_and_ailments() {
    let (mut w, rules) = field();
    w.map[Tile::new(10, 10)].ground = Ground::Basin;
    w.map[Tile::new(12, 10)].wet = true;
    let rivet = put(&mut w, &rules, "rivet", at(105, 105));
    let volt = put(&mut w, &rules, "volt", at(125, 105));
    let pace = |w: &World, id: UnitId| w.units.get(id).map_or(0, |u| sg_walk::pace_of(w, &rules, u));
    let usual = |key: &str| rules.kind(rules.named(key)).speed;
    assert_eq!(pace(&w, rivet), usual("rivet"));
    assert_eq!(pace(&w, volt), usual("volt") * 120 / 100);
    w.tide.high = true;
    assert_eq!(pace(&w, rivet), usual("rivet") * 60 / 100);
    if let Some(u) = w.units.get_mut(rivet) {
        u.ails.push(Ailment { what: Affliction::Held, until: 99, by: PlayerId(1) });
    }
    assert_eq!(pace(&w, rivet), 0);
}

/// How long a tick takes with 400 who cross each other's ways. Says much only with `--release`.
#[test]
fn four_hundred() {
    let (mut w, rules) = terrace(4);
    for x in 4..44 {
        for y in [10, 38] {
            w.map[Tile::new(x, y)].blocked = x % 9 < 5;
        }
    }
    let ids: Vec<UnitId> = (0..400).map(|i| put(&mut w, &rules, MIX[i as usize % 6], at(20 + 20 * (i % 10) + 250 * (i % 2), 20 + 11 * (i / 10)))).collect();
    let (mut most, mut sum) = (0, 0);
    const TICKS: u32 = 400;
    for tick in 0..TICKS {
        if tick % 100 == 0 {
            for (i, id) in ids.iter().enumerate() {
                let side = i32::from((i as u32 + tick / 100).is_multiple_of(2));
                send(&mut w, *id, Go::To(at(40 + 250 * side + 7 * (i as i32 % 20), 60 + 18 * (i as i32 / 20)), ONE / 4));
            }
        }
        w.begin();
        let from = std::time::Instant::now();
        sg_walk::step(&mut w, &rules, &mut Vec::new());
        let took = from.elapsed().as_micros();
        w.end(&rules);
        most = most.max(took);
        sum += took;
    }
    println!("400 units: {} us a tick, at most {most}", sum / u128::from(TICKS));
    let mut large = Map::new(128, 128);
    large.tiles().for_each(|t| large[t].blocked = t.x % 16 == 7 && t.y % 32 > 3);
    let w = World { map: large, ..World::default() };
    let from = std::time::Instant::now();
    let long: u32 = (0..20).filter_map(|i| sg_walk::steps(&w, Tile::new(1, 1), Tile::new(120, 100 + i), Moves::Foot)).sum();
    println!("a field of 128 x 128: {} us ({long})", from.elapsed().as_micros() / 20);
}
