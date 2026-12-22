use crate::*;

const ME: PlayerId = PlayerId(0);
const FOE: PlayerId = PlayerId(1);
const FRIEND: PlayerId = PlayerId(2);

/// 48 by 48; east of x = 24 lies a plateau. Player 2 is allied with player 0.
fn world() -> (World, Rules) {
    let mut map = Map::new(48, 48);
    for t in map.tiles().filter(|t| t.x >= 24) {
        map[t].level = 1;
    }
    let players = [0, 1, 0].map(|team| Player { team, ..Player::default() }).to_vec();
    (World { map, players, ..World::default() }, sg_rules::rules())
}
fn put(w: &mut World, rules: &Rules, key: &str, p: PlayerId, x: u8, y: u8) -> UnitId {
    let k = rules.named(key);
    let at = rules.kind(k).size.map_or(Tile::new(x, y).middle(), |s| middle_of(Tile::new(x, y), s));
    w.put(rules, NewUnit::of(k, p, at))
}
fn run(w: &mut World, rules: &Rules, ticks: u32) {
    for _ in 0..ticks {
        w.begin();
        step(w, rules, &mut Vec::new());
        w.end(rules);
    }
}
fn unit(w: &mut World, id: UnitId) -> &mut Unit {
    w.units.get_mut(id).unwrap()
}

#[test]
fn from_below_nobody_sees_up() {
    let (mut w, rules) = world();
    let low = put(&mut w, &rules, "rivet", ME, 22, 10);
    let high = put(&mut w, &rules, "rivet", FOE, 25, 10);
    run(&mut w, &rules, 4);
    assert!(!seen_now(&w, ME, high) && seen_now(&w, FOE, low));
    assert!(sees_tile(&w, ME, Tile::new(23, 10)) && !sees_tile(&w, ME, Tile::new(24, 10)));
    // On the last tile of a ramp one looks over the edge, at its foot not yet.
    for x in 22..24 {
        w.map[Tile::new(x, 10)].ramp = true;
    }
    run(&mut w, &rules, 4);
    assert!(!seen_now(&w, ME, high));
    unit(&mut w, low).at = Tile::new(23, 10).middle();
    run(&mut w, &rules, 4);
    assert!(seen_now(&w, ME, high));
    // A flyer of an ally shows it to both; what was seen stays known as ground.
    unit(&mut w, low).at = Tile::new(3, 10).middle();
    run(&mut w, &rules, 4);
    assert!(!seen_now(&w, ME, high));
    put(&mut w, &rules, "gull", FRIEND, 20, 10);
    run(&mut w, &rules, 4);
    assert!(seen_now(&w, ME, high) && seen_now(&w, FRIEND, high));
    assert_eq!(w.known[0].tiles, w.known[2].tiles);
}

#[test]
fn who_strikes_from_the_dark_is_seen_for_two_seconds() {
    let (mut w, rules) = world();
    let low = put(&mut w, &rules, "rivet", ME, 22, 10);
    let car = put(&mut w, &rules, "boxcar", FOE, 26, 10);
    let inside = put(&mut w, &rules, "rivet", FOE, 26, 10);
    unit(&mut w, inside).inside = Some(car);
    run(&mut w, &rules, 4);
    assert!(!seen_now(&w, ME, car));
    let now = w.tick + 1;
    let u = unit(&mut w, inside);
    (u.fight.last_blow, u.fight.target) = (now, Some(low));
    run(&mut w, &rules, 1);
    assert!(seen_now(&w, ME, car) && seen_now(&w, FRIEND, car), "the transport shows itself");
    run(&mut w, &rules, secs(2) - 1);
    assert!(seen_now(&w, ME, car));
    run(&mut w, &rules, 1);
    assert!(!seen_now(&w, ME, car));
    // Who reaches down with a rope is seen as long as it holds.
    let hoist = put(&mut w, &rules, "hoist", FOE, 27, 12);
    unit(&mut w, hoist).rig.hook = Some((low, 0));
    run(&mut w, &rules, secs(3));
    assert!(seen_now(&w, ME, hoist) && !seen_now(&w, ME, car));
}

#[test]
fn hiding_and_finding() {
    let (mut w, rules) = world();
    put(&mut w, &rules, "rivet", ME, 10, 10);
    let lookout = put(&mut w, &rules, "lookout", FOE, 12, 10);
    let angler = put(&mut w, &rules, "angler", FOE, 12, 12);
    let dancer = put(&mut w, &rules, "amaranth", FOE, 12, 14);
    let sees = |w: &World| [lookout, angler, dancer].map(|id| seen_now(w, ME, id));
    run(&mut w, &rules, 4);
    assert_eq!(sees(&w), [true, true, false]);
    unit(&mut w, angler).set = true;
    run(&mut w, &rules, secs(3));
    assert_eq!(sees(&w), [false; 3]);
    // One step, one blow, one lamp.
    w.begin();
    unit(&mut w, lookout).at.x += 200;
    unit(&mut w, dancer).fight.last_blow = w.tick;
    let until = w.tick + 10;
    unit(&mut w, angler).ails.push(Ailment { what: Affliction::Revealed, until, by: ME });
    step(&mut w, &rules, &mut Vec::new());
    assert_eq!(sees(&w), [true; 3]);
    run(&mut w, &rules, 41);
    assert_eq!(sees(&w), [true, false, false]);
    run(&mut w, &rules, 20);
    assert_eq!(sees(&w), [false; 3]);
    let owner = [lookout, angler, dancer].iter().all(|id| seen_now(&w, FOE, *id));
    assert!(owner);
    // A detector finds them only within its own sight.
    let facet = put(&mut w, &rules, "facet", ME, 30, 12);
    run(&mut w, &rules, 4);
    assert_eq!(sees(&w), [false; 3]);
    unit(&mut w, facet).at = Tile::new(16, 12).middle();
    run(&mut w, &rules, 1);
    assert_eq!(sees(&w), [true; 3]);
    assert!(w.units.get(dancer).unwrap().hidden, "found, but still hidden from others");
}

#[test]
fn a_flare_shows_all() {
    let (mut w, rules) = world();
    let dancer = put(&mut w, &rules, "amaranth", FOE, 40, 40);
    let z = Zone { kind: ZoneKind::Flare, player: ME, at: Tile::new(41, 41).middle(), radius: 4 * ONE, from: 0, until: 20, of: None };
    w.zones.add(z);
    run(&mut w, &rules, 8);
    assert!(seen_now(&w, FRIEND, dancer) && sees_tile(&w, ME, Tile::new(40, 40)));
    run(&mut w, &rules, 20);
    assert!(!seen_now(&w, ME, dancer) && !sees_tile(&w, ME, Tile::new(40, 40)));
}

#[test]
fn buildings_are_remembered_until_the_place_is_seen_empty() {
    let (mut w, rules) = world();
    let scout = put(&mut w, &rules, "gull", ME, 10, 10);
    let hall = put(&mut w, &rules, "crewhall", FOE, 14, 10);
    let post = put(&mut w, &rules, "nailpost", FOE, 14, 14);
    run(&mut w, &rules, 4);
    assert_eq!(w.known[0].remembered.len(), 2);
    assert_eq!(ghosts(&w, ME).count(), 0);
    unit(&mut w, scout).at = Tile::new(40, 40).middle();
    run(&mut w, &rules, 4);
    assert_eq!(ghosts(&w, ME).count(), 2);
    // One falls, one drives off, both in the dark: nobody knows.
    unit(&mut w, hall).gone = Some(Gone::Killed(ME));
    unit(&mut w, post).rig.packed = true;
    unit(&mut w, post).at = Tile::new(14, 30).middle();
    run(&mut w, &rules, 8);
    assert_eq!(ghosts(&w, FRIEND).count(), 2);
    // The wagon is seen on its way: its old place is no riddle any more.
    unit(&mut w, scout).at = Tile::new(14, 32).middle();
    run(&mut w, &rules, 4);
    assert_eq!(w.known[0].remembered.iter().map(|r| r.unit).collect::<Vec<_>>(), [hall]);
    unit(&mut w, scout).at = Tile::new(20, 10).middle();
    run(&mut w, &rules, 4);
    assert!(w.known[0].remembered.is_empty());
}

/// Four players with 200 each. `cargo test -p sg-sight --release -- --ignored --nocapture`
#[test]
#[ignore = "a stopwatch, not a test"]
fn how_long() {
    let rules = sg_rules::rules();
    let mut map = Map::new(128, 128);
    for t in map.tiles().filter(|t| t.x / 16 % 2 == 0) {
        map[t].level = 1;
    }
    let players = (0..4).map(|team| Player { team, ..Player::default() }).collect();
    let mut w = World { map, players, ..World::default() };
    let keys = ["rivet", "lookout", "amaranth", "facet", "gull", "nailpost"];
    for i in 0..800_u32 {
        let (x, y) = ((i * 37 % 120 + 4) as u8, (i * 53 % 113 + 4) as u8);
        put(&mut w, &rules, keys[i as usize % keys.len()], PlayerId((i % 4) as u8), x, y);
    }
    run(&mut w, &rules, 1);
    let mut worst = std::time::Duration::ZERO;
    let mut all = worst;
    for _ in 0..200 {
        w.begin();
        let from = std::time::Instant::now();
        step(&mut w, &rules, &mut Vec::new());
        let took = from.elapsed();
        (worst, all) = (worst.max(took), all + took);
    }
    println!("mean {:?}, worst {worst:?}", all / 200);
}

#[test]
fn look() {
    let (_, rules) = world();
    let mut map = Map::new(96, 96);
    for t in map.tiles() {
        let (x, y) = (i32::from(t.x), i32::from(t.y));
        let c = &mut map[t];
        if (x - 20).pow(2) + (y - 22).pow(2) < 260 { c.level = 1; }
        if (x - 16).pow(2) + (y - 16).pow(2) < 60 { c.level = 2; }
        if (x - 76).pow(2) + (y - 74).pow(2) < 260 { c.level = 1; }
        if (x + y - 96).abs() < 9 { c.ground = if (x - y).abs() < 14 { Ground::Basin } else { Ground::Deep }; }
        if (30..34).contains(&y) && (32..37).contains(&x) { c.ramp = true; c.ground = Ground::Land; }
        if (60..66).contains(&y) && (10..30).contains(&x) { c.ground = Ground::Rock; }
        if (x - 70).pow(2) + (y - 70).pow(2) < 50 { c.wet = true; }
    }
    let players = [0, 1].map(|team| Player { team, ..Player::default() }).to_vec();
    let mut w = World { map, players, ..World::default() };
    for i in 0..5 { w.fields.add(Field { good: Good::Salt, at: Tile::new(26 + i, 10), left: 9, full: 9, used_by: None }); }
    w.fields.add(Field { good: Good::Glow, at: Tile::new(30, 16), left: 9, full: 9, used_by: None });
    put(&mut w, &rules, "yard", ME, 20, 22);
    put(&mut w, &rules, "wellspring", FOE, 74, 72);
    put(&mut w, &rules, "broodpool", FOE, 66, 66);
    let g = put(&mut w, &rules, "gull", ME, 64, 64);
    for i in 0..8 { put(&mut w, &rules, "rivet", ME, 28 + i % 4 * 2, 26 + i / 4 * 2); put(&mut w, &rules, "nipper", FOE, 44 + i, 40); }
    put(&mut w, &rules, "landship", ME, 38, 36);
    run(&mut w, &rules, 4);
    unit(&mut w, g).at = Tile::new(50, 44).middle();
    run(&mut w, &rules, 4);
    let mut out = b"P6 192 96 255\n".to_vec();
    let (a, b) = (minimap(&w, &rules, ME, false).2, { w.tide.level = 1000; minimap(&w, &rules, ME, true).2 });
    for y in 0..96 { for d in a[y * 96..][..96].iter().chain(&b[y * 96..][..96]) { out.extend(&d[..3]); } }
    std::fs::write("C:/Users/Caldor/AppData/Local/Temp/claude/5766838d86471872/1527f438-7a93-440c-ae98-79eef2305c89/scratchpad/m.ppm", out).unwrap();
}
