use crate::*;

const ME: PlayerId = PlayerId(0);
const FOE: PlayerId = PlayerId(1);
const HERE: Tile = Tile::new(20, 20);

/// Flat ground, two players with plenty of everything, no walls. Those who should walk are put there (see `run`).
fn world(people: People) -> (World, Rules) {
    let rules = sg_rules::rules();
    let mut w = World { seed: 7, map: Map::new(48, 48), ..World::default() };
    for team in 0..2 {
        w.players.push(Player { people, team, salt: 2000, glow: 2000, ..Player::default() });
    }
    w.map.cells.iter_mut().for_each(|c| c.wet = true);
    (w, rules)
}
fn put(w: &mut World, rules: &Rules, by: PlayerId, key: &str, at: Tile) -> UnitId {
    let kind = rules.named(key);
    let middle = rules.kind(kind).size.map_or(at.middle(), |s| middle_of(at, s));
    w.put(rules, NewUnit::of(kind, by, middle))
}
/// Everything the test's peoples can need, away from the place where things happen.
fn all_needs(w: &mut World, rules: &Rules, key: &str) {
    for (i, n) in rules.kind(rules.named(key)).needs.clone().into_iter().enumerate() {
        put(w, rules, ME, rules.kind(n).key, Tile::new(5 + 6 * i as u8, 40));
    }
}
/// Ticks with only this lane at work; whoever wants to go somewhere is there at once.
fn run(w: &mut World, rules: &Rules, ticks: u32) -> Vec<Event> {
    let mut out = Vec::new();
    for _ in 0..ticks {
        w.begin();
        step(w, rules, &mut out);
        for id in w.units.ids() {
            let Some(u) = w.units.get(id) else { continue };
            let order_move = match u.order() {
                Some(Order::Move(p)) => Some(*p),
                _ => None,
            };
            let to = match u.go {
                Go::To(p, near) if u.at.dist(p) > near => Some(Pos { x: p.x, y: p.y + near }),
                Go::Near(b, _) => w.units.get(b).map(|b| Pos { x: b.at.x, y: b.at.y + b.radius + ONE / 2 }),
                _ => order_move,
            };
            let u = w.units.get_mut(id).unwrap();
            u.at = to.unwrap_or(u.at);
            if order_move.is_some() {
                u.done();
            }
        }
        w.end(rules);
    }
    out
}
fn say(w: &mut World, by: PlayerId, units: Vec<UnitId>, what: What) {
    let tick = w.tick + 1;
    w.queue.push(Command { tick, by, units, what });
}
fn order(w: &mut World, id: UnitId, o: Order) {
    w.units.get_mut(id).unwrap().orders.push(o);
}
fn find(w: &World, rules: &Rules, key: &str) -> Option<UnitId> {
    w.units.iter().find(|(_, u)| u.player == ME && rules.kind(u.kind).key == key).map(|r| r.0)
}
fn whys(out: &[Event]) -> Vec<Refusal> {
    out.iter().filter_map(|e| if let Event::Refused { why, .. } = e { Some(*why) } else { None }).collect()
}

#[test]
fn rigfolk_must_stay_at_work_and_help_is_quicker() {
    let (mut w, rules) = world(People::Rig);
    let kind = rules.named("bunkhouse");
    let time = rules.kind(kind).time;
    all_needs(&mut w, &rules, "bunkhouse");
    let mules: Vec<UnitId> = (0..3).map(|i| put(&mut w, &rules, ME, "mule", Tile::new(10 + i, 10))).collect();
    order(&mut w, mules[0], Order::Build(kind, HERE));
    let salt = w.players[0].salt;
    let out = run(&mut w, &rules, time / 2);
    let site = find(&w, &rules, "bunkhouse").expect("a site");
    assert!(out.iter().any(|e| matches!(e, Event::Placed { unit, .. } if *unit == site)));
    assert_eq!(w.players[0].salt, salt - rules.kind(kind).salt);
    let hp = w.units.get(site).unwrap().hp;
    assert!(hp > rules.kind(kind).hp / 3 && hp < rules.kind(kind).hp, "{hp}");
    assert!(!w.map.walkable(HERE));
    // Called away: nothing goes on. Damage done meanwhile stays.
    w.units.get_mut(mules[0]).unwrap().orders.clear();
    w.units.get_mut(site).unwrap().hp -= 50;
    let done = w.units.get(site).unwrap().base.site.clone().unwrap().done;
    run(&mut w, &rules, 50);
    assert_eq!(w.units.get(site).unwrap().base.site.as_ref().unwrap().done, done);
    // Three together do the rest in half the time.
    for m in &mules {
        order(&mut w, *m, Order::Build(kind, HERE));
    }
    let out = run(&mut w, &rules, (time - done) / 2 + 5);
    assert!(out.iter().any(|e| matches!(e, Event::Built { .. })));
    assert_eq!(w.units.get(site).unwrap().hp, rules.kind(kind).hp - 50);
    run(&mut w, &rules, 2);
    assert!(mules.iter().all(|m| w.units.get(*m).unwrap().orders.is_empty()));
    assert_eq!(w.players[0].salt, salt - rules.kind(kind).salt);
}

#[test]
fn siphon_becomes_the_building_and_gleaner_goes() {
    for (people, worker, key) in [(People::Brine, "siphon", "kelpbed"), (People::Vit, "gleaner", "heliostat")] {
        let (mut w, rules) = world(people);
        all_needs(&mut w, &rules, key);
        let kind = rules.named(key);
        let id = put(&mut w, &rules, ME, worker, HERE);
        order(&mut w, id, Order::Build(kind, HERE));
        run(&mut w, &rules, 6);
        assert!(find(&w, &rules, key).is_some(), "{key}");
        match people {
            People::Brine => assert!(w.units.get(id).is_none()),
            _ => assert!(w.units.get(id).unwrap().orders.is_empty()),
        }
        // Not from the foot of a cliff, and nothing is paid.
        let low = put(&mut w, &rules, ME, worker, Tile::new(30, 33));
        (28..32).for_each(|y| (0..48).for_each(|x| w.map[Tile::new(x, y)].level = 1));
        order(&mut w, low, Order::Build(kind, Tile::new(30, 31)));
        let salt = w.players[0].salt;
        step(&mut w, &rules, &mut Vec::new());
        assert!(w.asks.units.is_empty() && w.players[0].salt == salt);
        w.units.get_mut(low).unwrap().orders.clear();
        let before = w.players[0].room;
        let out = run(&mut w, &rules, rules.kind(kind).time + 2);
        assert!(out.iter().any(|e| matches!(e, Event::Built { .. })), "{key}");
        assert!(w.players[0].room > before);
    }
}

#[test]
fn places_are_refused_with_a_reason() {
    let (mut w, rules) = world(People::Brine);
    let (spring, bed, bloom) = (rules.named("wellspring"), rules.named("kelpbed"), rules.named("ventbloom"));
    let vent = Tile::new(30, 30);
    w.fields.add(Field { good: Good::Glow, at: vent, left: 500, full: 500, used_by: None });
    w.fields.add(Field { good: Good::Salt, at: Tile::new(10, 10), left: 500, full: 500, used_by: None });
    let may = |w: &World, kind, x, y| may_build(w, &rules, ME, kind, Tile::new(x, y));
    assert_eq!(may(&w, bed, 20, 20), Ok(()));
    assert_eq!(may(&w, bed, 0, 0), Err(Refusal::Place));
    assert_eq!(may(&w, bed, 30, 30), Err(Refusal::Vent));
    assert_eq!(may(&w, bloom, 20, 20), Err(Refusal::Vent));
    assert_eq!(may(&w, bloom, 30, 30), Ok(()));
    assert_eq!(snap(&w, &rules, bloom, Tile::new(31, 32)), vent);
    // Covers 12 to 15: two free tiles are too few, three will do.
    assert_eq!(may(&w, spring, 15, 10), Err(Refusal::Place));
    assert_eq!(may(&w, spring, 16, 10), Ok(()));
    w.map[Tile::new(20, 20)].wet = false;
    assert_eq!(may(&w, bed, 20, 20), Err(Refusal::Wet));
    w.map[Tile::new(25, 20)].level = 1;
    assert_eq!(may(&w, bed, 25, 20), Err(Refusal::Place));
    w.map[Tile::new(25, 25)].ground = Ground::Basin;
    assert_eq!(may(&w, bed, 25, 25), Err(Refusal::Place));
    w.known = vec![Known { tiles: vec![0; 48 * 48], ..Known::default() }; 2];
    assert_eq!(may(&w, bed, 40, 40), Err(Refusal::Place));
    w.known.clear();
    let foe = put(&mut w, &rules, FOE, "snapper", Tile::new(40, 40));
    w.sort_grid();
    assert_eq!(may(&w, bed, 40, 40), Ok(()), "an enemy one doesn't see is not given away");
    w.units.get_mut(foe).unwrap().seen_by = 1;
    assert_eq!(may(&w, bed, 40, 40), Err(Refusal::Place));
}

#[test]
fn own_ones_step_aside_and_a_pump_marks_its_vent() {
    let (mut w, rules) = world(People::Rig);
    all_needs(&mut w, &rules, "gluepump");
    let f = w.fields.add(Field { good: Good::Glow, at: HERE, left: 500, full: 500, used_by: None });
    let mule = put(&mut w, &rules, ME, "mule", HERE);
    let idle = put(&mut w, &rules, ME, "rivet", HERE);
    let kind = rules.named("gluepump");
    order(&mut w, mule, Order::Build(kind, HERE));
    run(&mut w, &rules, 10);
    let site = find(&w, &rules, "gluepump").expect("a site");
    assert_eq!(w.fields.get(f).unwrap().used_by, Some(site));
    for id in [mule, idle] {
        assert!(!w.covered(middle_of(HERE, (2, 2)), (2, 2)).contains(&w.units.get(id).unwrap().at.tile()));
    }
    run(&mut w, &rules, rules.kind(kind).time + 4);
    assert_eq!(w.units.get(mule).unwrap().order(), Some(&Order::Harvest(f)), "whoever built the pump works there");
    say(&mut w, ME, vec![site], What::TearDown);
    run(&mut w, &rules, 2);
    assert_eq!(w.fields.get(f).unwrap().used_by, None);
    assert!(w.map.walkable(HERE));
}

#[test]
fn queue_is_full_after_five_and_cancel_pays_back() {
    let (mut w, rules) = world(People::Rig);
    let yard = put(&mut w, &rules, ME, "yard", HERE);
    let mule = rules.named("mule");
    for _ in 0..7 {
        say(&mut w, ME, vec![yard], What::Make { kind: mule, one: true });
    }
    // Somebody else's building is not theirs to use.
    say(&mut w, FOE, vec![yard], What::Unmake { place: 0 });
    let out = run(&mut w, &rules, 1);
    assert_eq!(whys(&out), [Refusal::Queue], "once, not twice");
    assert_eq!(w.units.get(yard).unwrap().base.queue.len(), 5);
    assert_eq!(w.players[0].salt, 2000 - 5 * rules.kind(mule).salt);
    assert_eq!(w.players[0].room_used, 5);
    say(&mut w, ME, vec![yard], What::Unmake { place: 4 });
    say(&mut w, ME, vec![yard], What::Unmake { place: 9 });
    say(&mut w, ME, vec![yard], What::Rally(Target::Place(Tile::new(20, 2).middle())));
    let out = run(&mut w, &rules, rules.kind(mule).time + 1);
    assert_eq!(w.players[0].salt, 2000 - 4 * rules.kind(mule).salt);
    let new = out.iter().find_map(|e| if let Event::Made { unit, at, .. } = e { Some((*unit, *at)) } else { None });
    let (_, at) = new.expect("a Mule");
    assert!(at.y < HERE.middle().y - 2 * ONE, "comes out at the side of the rally point");
    say(&mut w, ME, vec![yard], What::TearDown);
    run(&mut w, &rules, 1);
    assert_eq!(w.players[0].salt, 2000 - rules.kind(mule).salt);
    // An upgrade: once at a time, dearer each time, and it stays learnt.
    let Some((i, up)) = rules.upgrades.iter().enumerate().find(|(_, u)| u.people == People::Rig && u.levels > 1) else { return };
    let (id, what) = (UpgradeId(i as u16), Making::Upgrade(UpgradeId(i as u16)));
    for (n, need) in up.needs.iter().chain([&up.at]).enumerate() {
        put(&mut w, &rules, ME, rules.kind(*need).key, Tile::new(5 + 6 * n as u8, 40));
    }
    let houses = w.units.ids();
    say(&mut w, ME, houses.clone(), What::Learn(id));
    run(&mut w, &rules, 1);
    assert_eq!(may_learn(&w, &rules, ME, id), Err(Refusal::Queue));
    assert_eq!(price_of(&w, &rules, ME, &what), (up.salt, up.glow));
    let out = run(&mut w, &rules, up.time);
    assert!(out.contains(&Event::Learnt { player: ME, upgrade: id, level: 1 }));
    assert_eq!(price_of(&w, &rules, ME, &what), (up.salt * 3 / 2, up.glow * 3 / 2));
}

#[test]
fn eggs_wait_in_the_pool_and_supply_is_counted() {
    let (mut w, rules) = world(People::Brine);
    put(&mut w, &rules, ME, "wellspring", Tile::new(40, 40));
    let pool = put(&mut w, &rules, ME, "broodpool", HERE);
    let nipper = rules.named("nipper");
    let room = rules.kind(rules.named("wellspring")).gives_room;
    let each = rules.kind(nipper).room * i32::from(rules.kind(nipper).brood);
    for _ in 0..9 {
        say(&mut w, ME, vec![pool], What::Make { kind: nipper, one: false });
    }
    let out = run(&mut w, &rules, 1);
    let fits = (room / each).min(EGGS as i32);
    assert_eq!(w.units.get(pool).unwrap().brine.eggs.len() as i32, fits);
    assert_eq!(w.players[0].room_used, fits * each);
    assert_eq!(whys(&out), [if fits < EGGS as i32 { Refusal::Room } else { Refusal::Queue }]);
    let run_on = run(&mut w, &rules, 5);
    assert!(whys(&run_on).is_empty());
    assert_eq!(w.players[0].room_used, fits * each, "the same when it is counted anew");
}

#[test]
fn glass_needs_light_and_the_kiln_is_quicker() {
    let (mut w, rules) = world(People::Vit);
    let lens = put(&mut w, &rules, ME, "greatlens", Tile::new(40, 40));
    let kiln = put(&mut w, &rules, ME, "kiln", HERE);
    let flint = rules.named("flint");
    let time = rules.kind(flint).time;
    say(&mut w, ME, vec![kiln], What::Make { kind: flint, one: true });
    let out = run(&mut w, &rules, time * 100 / 135 + 3);
    assert!(out.iter().any(|e| matches!(e, Event::Made { .. })));
    w.players[0].focus = Focus::Edge;
    say(&mut w, ME, vec![kiln], What::Make { kind: flint, one: true });
    run(&mut w, &rules, time / 2);
    let done = w.units.get(kiln).unwrap().base.done;
    assert_eq!(done, time / 2);
    w.units.get_mut(lens).unwrap().gone = Some(Gone::Used);
    run(&mut w, &rules, 20);
    assert!(w.units.get(kiln).unwrap().base.stuck && w.units.get(kiln).unwrap().base.done <= done + 1);
}

#[test]
fn waits_a_while_for_salt() {
    let (mut w, rules) = world(People::Vit);
    all_needs(&mut w, &rules, "heliostat");
    let id = put(&mut w, &rules, ME, "gleaner", HERE);
    let kind = rules.named("heliostat");
    w.players[0].salt = 0;
    order(&mut w, id, Order::Build(kind, HERE));
    assert_eq!(whys(&run(&mut w, &rules, 60)), [Refusal::Salt]);
    w.players[0].salt = rules.kind(kind).salt;
    run(&mut w, &rules, 5);
    assert!(find(&w, &rules, "heliostat").is_some());
    assert_eq!(w.players[0].salt, 0);
    order(&mut w, id, Order::Build(kind, Tile::new(30, 30)));
    assert_eq!(whys(&run(&mut w, &rules, 200)), [Refusal::Salt; 2]);
    assert!(w.units.get(id).unwrap().orders.is_empty());
}

#[test]
fn a_site_named_twice_in_one_teardown_pays_once() {
    let (mut w, rules) = world(People::Rig);
    all_needs(&mut w, &rules, "gluepump");
    w.fields.add(Field { good: Good::Glow, at: HERE, left: 500, full: 500, used_by: None });
    let mule = put(&mut w, &rules, ME, "mule", HERE);
    let kind = rules.named("gluepump");
    order(&mut w, mule, Order::Build(kind, HERE));
    run(&mut w, &rules, 10);
    let site = find(&w, &rules, "gluepump").expect("a site");
    let before = w.players[0].salt;
    say(&mut w, ME, vec![site, site], What::TearDown);
    run(&mut w, &rules, 1);
    assert_eq!(w.players[0].salt - before, rules.kind(kind).salt * 3 / 4, "once, not twice");
}

#[test]
fn a_rally_point_on_a_foe_follows_it_and_does_not_show_where_it_is() {
    let (mut w, rules) = world(People::Rig);
    let yard = put(&mut w, &rules, ME, "yard", HERE);
    let foe = put(&mut w, &rules, FOE, "rivet", Tile::new(30, 30));
    w.units.get_mut(foe).unwrap().seen_by = 0;
    say(&mut w, ME, vec![yard], What::Rally(Target::Unit(foe)));
    run(&mut w, &rules, 1);
    let b = w.units.get(yard).unwrap();
    let orders = exit::marching_orders(&w, &rules, b, rules.named("rivet"));
    assert_eq!(orders, vec![Order::Attack(foe)], "it goes on after the foe, by sight and by memory, not to its place now");
}
