use crate::{check::Watch, player::Person, print_of, step};
use sg_contract::*;

fn setup(peoples: [People; 2], person: bool) -> Setup {
    let seat = |i: usize| Seat { people: peoples[i], team: i as u8, computer: (i == 1 || !person).then_some(Skill::Sharp) };
    Setup { level: "twinbay".into(), seed: 7, seats: vec![seat(0), seat(1)] }
}
fn run(w: &mut World, rules: &Rules, until: u32) {
    let mut me = w.players.first().is_some_and(|p| p.computer.is_none()).then(|| Person::new(PlayerId(0)));
    while w.tick < until && w.over.is_none() {
        if let Some(p) = &mut me {
            let said = p.think(w, rules);
            w.queue.extend(said);
        }
        step(w, rules);
    }
}

#[test]
fn the_same_game_twice_is_the_same() {
    let rules = sg_rules::rules();
    let setup = setup([People::Rig, People::Brine], true);
    let (mut a, mut b) = (sg_maps::start(&setup, &rules), sg_maps::start(&setup, &rules));
    for part in 1..=4 {
        run(&mut a, &rules, secs(45) * part);
        run(&mut b, &rules, secs(45) * part);
        assert_eq!(print_of(&a), print_of(&b), "after {} s", 45 * part);
    }
    assert!(a.units.len() > 14, "somebody has worked");
}
#[test]
fn a_loaded_save_goes_on_like_the_original() {
    let rules = sg_rules::rules();
    let mut a = sg_maps::start(&setup([People::Vit, People::Brine], false), &rules);
    for part in 1..=4 {
        run(&mut a, &rules, secs(50) * part - secs(25));
        let mut b = sg_maps::load(&sg_maps::save(&a)).expect("a save can be loaded");
        assert_eq!(print_of(&a), print_of(&b), "just loaded");
        run(&mut a, &rules, secs(50) * part);
        run(&mut b, &rules, secs(50) * part);
        assert_eq!(print_of(&a), print_of(&b), "part {part}");
    }
}

/// Flat ground with a few of these.
fn yard(rules: &Rules, what: &[(&str, u8, i32, i32)]) -> (World, Vec<UnitId>) {
    let mut w = World { map: Map::new(48, 48), level: "arena".into(), ..World::default() };
    w.tide.turns = u32::MAX;
    for team in 0..2 {
        w.players.push(Player { team, salt: 500, glow: 500, ..Player::default() });
        w.known.push(Known { tiles: vec![2; w.map.cells.len()], ..Known::default() });
        w.income.push(Income::default());
        w.minds.push(Mind::default());
    }
    let ids = what.iter().map(|(key, p, x, y)| {
        let at = Pos { x: x * ONE + ONE / 2, y: y * ONE + ONE / 2 };
        let id = w.put(rules, NewUnit::of(rules.named(key), PlayerId(*p), at));
        if let Some(u) = w.units.get_mut(id) {
            u.seen_by = 3;
        }
        id
    });
    let ids = ids.collect();
    (w, ids)
}
fn tell(w: &mut World, rules: &Rules, units: &[UnitId], order: Order, queue: bool) -> Vec<Event> {
    let mut out = Vec::new();
    w.now = vec![Command { tick: w.tick, by: PlayerId(0), units: units.to_vec(), what: What::Order { order, queue } }];
    crate::obey::step(w, rules, &mut out);
    out
}
fn orders(w: &World, id: UnitId) -> Vec<Order> {
    w.units.get(id).map(|u| u.orders.clone()).unwrap_or_default()
}

#[test]
fn a_right_click_makes_sense_for_everybody() {
    let rules = sg_rules::rules();
    let (mut w, ids) =
        yard(&rules, &[("rivet", 0, 10, 10), ("mule", 0, 12, 10), ("boxcar", 0, 14, 10), ("nipper", 1, 20, 10), ("dozer", 0, 16, 14)]);
    let salt = w.fields.add(Field { good: Good::Salt, at: Tile::new(5, 5), left: 100, full: 100, used_by: None });
    let [rivet, mule, boxcar, nipper, dozer] = ids[..] else { panic!() };
    tell(&mut w, &rules, &[rivet, mule], Order::Harvest(salt), false);
    assert_eq!(orders(&w, mule), [Order::Harvest(salt)]);
    assert!(matches!(orders(&w, rivet)[..], [Order::Move(_)]));
    // On a friend: come along, get in; on a stranger's unit: nothing at all.
    tell(&mut w, &rules, &[rivet], Order::Attack(dozer), false);
    assert_eq!(orders(&w, rivet), [Order::Follow(dozer)]);
    tell(&mut w, &rules, &[rivet], Order::Attack(boxcar), false);
    assert_eq!(orders(&w, rivet), [Order::Board(boxcar)]);
    tell(&mut w, &rules, &[nipper], Order::Hold, false);
    assert_eq!(orders(&w, nipper), []);
    tell(&mut w, &rules, &[rivet], Order::Attack(nipper), false);
    assert_eq!(orders(&w, rivet), [Order::Attack(nipper)]);
    // One builds, and goes back to the salt; a dead id is no harm.
    let house = Order::Build(rules.named("bunkhouse"), Tile::new(20, 20));
    tell(&mut w, &rules, &[rivet, mule, UnitId(999)], house, false);
    assert_eq!(orders(&w, mule), [house, Order::Harvest(salt)]);
    assert_eq!(orders(&w, rivet), [Order::Attack(nipper)]);
    tell(&mut w, &rules, &[mule], Order::Build(rules.named("crewhall"), Tile::new(30, 20)), true);
    assert_eq!(orders(&w, mule).last(), Some(&Order::Harvest(salt)));
    assert_eq!(orders(&w, mule).len(), 3);
    let out = tell(&mut w, &rules, &[rivet], Order::Attack(UnitId(999)), false);
    assert_eq!(out, [Event::Refused { player: PlayerId(0), why: Refusal::Target }]);
}
#[test]
fn a_group_gets_places_beside_each_other_with_blades_in_front() {
    let rules = sg_rules::rules();
    let mut what: Vec<(&str, u8, i32, i32)> = (0..12).map(|i| ("rivet", 0, 5 + i % 4, 20 + i / 4)).collect();
    what.extend([("dozer", 0, 4, 21), ("dozer", 0, 4, 23), ("gull", 0, 6, 22)]);
    let (mut w, ids) = yard(&rules, &what);
    let goal = Pos { x: 30 * ONE, y: 21 * ONE };
    tell(&mut w, &rules, &ids, Order::AttackMove(goal), false);
    let places: Vec<(Pos, i32)> = ids
        .iter()
        .filter_map(|id| w.units.get(*id))
        .filter_map(|u| if let Some(Order::AttackMove(p)) = u.order() { Some((*p, u.radius)) } else { None })
        .collect();
    assert_eq!(places.len(), 15);
    for (i, (a, ra)) in places[..14].iter().enumerate() {
        assert!(a.dist(goal) < 5 * ONE);
        assert!(places[..i].iter().all(|(b, rb)| a.dist(*b) >= ra + rb), "{i} stands on somebody");
    }
    // The way is eastward: the dozers stand farthest east. The flyer alone goes to the point itself.
    let front = places[..12].iter().map(|p| p.0.x).max().unwrap_or(0);
    assert!(places[12].0.x > front && places[13].0.x > front);
    assert_eq!(places[14].0, goal);
}
#[test]
fn crew_shares_wrecks_and_a_piledriver_sets_up_before_it_shoots() {
    let rules = sg_rules::rules();
    let (mut w, ids) = yard(
        &rules,
        &[("rivet", 0, 10, 10), ("rivet", 0, 11, 10), ("rivet", 0, 12, 10), ("piledriver", 0, 10, 14), ("broodpool", 1, 38, 14)],
    );
    let wreck = |x: i32| Wreck {
        kind: rules.named("dozer"),
        player: PlayerId(1),
        at: Pos { x: x * ONE, y: 8 * ONE },
        face: Pos { x: 0, y: ONE },
        hp: 100,
        salt: 60,
        since: 0,
        started: 0,
        by: None,
    };
    let (a, b) = (w.wrecks.add(wreck(9)), w.wrecks.add(wreck(13)));
    tell(&mut w, &rules, &ids[..3], Order::Man(a), false);
    let men: Vec<Order> = ids[..3].iter().flat_map(|id| orders(&w, *id)).collect();
    assert!(men.contains(&Order::Man(a)) && men.contains(&Order::Man(b)) && men.iter().any(|o| matches!(o, Order::Move(_))));
    tell(&mut w, &rules, &ids[3..4], Order::Attack(ids[4]), false);
    let set = Order::Cast(Ability::Set, Target::None);
    assert!(matches!(orders(&w, ids[3])[..], [Order::Move(_), s, Order::Attack(_)] if s == set));
}
#[test]
fn equal_money_and_groups_from_text() {
    let rules = sg_rules::rules();
    assert_eq!(crate::duel::read(&rules, "10 rivet, 2 dozer").map(|g| g.len()), Ok(2));
    assert!(crate::duel::read(&rules, "3 yard").is_err());
    let (a, b) = (rules.named("landship"), rules.named("nipper"));
    let (n, m) = crate::duel::fair(&rules, a, b);
    let (ca, cb) = (n as i32 * crate::duel::worth(&rules, a), m as i32 * crate::duel::worth(&rules, b));
    assert!((ca - cb).abs() * 5 < ca.max(cb), "{n} for {ca} against {m} for {cb}");
}

#[test]
fn who_is_out_gives_no_orders_at_all() {
    let rules = sg_rules::rules();
    let mut w = sg_maps::start(&setup([People::Vit, People::Rig], false), &rules);
    run(&mut w, &rules, secs(20));
    let me = PlayerId(0);
    w.players[0].lost = true;
    let worker = w.units.iter().find(|(_, u)| u.player == me && rules.kind(u.kind).worker).map(|r| r.0).expect("a worker");
    w.units.get_mut(worker).unwrap().harvest.stays = false;
    let fused = rules.kinds.iter().position(|k| k.people == People::Vit && k.size.is_none() && !k.fused_of.is_empty());
    let fused = KindId(fused.expect("a fused kind") as u16);
    let (focus, next) = (w.players[0].focus, w.players[0].focus_next);
    let tick = w.tick + 1;
    let said = [
        Command { tick, by: me, units: vec![worker], what: What::Stop },
        Command { tick, by: me, units: vec![], what: What::Focus(Focus::Ward) },
        Command { tick, by: me, units: vec![], what: What::Fuse(fused) },
    ];
    w.queue.extend(said);
    let events = step(&mut w, &rules);
    assert!(!w.units.get(worker).unwrap().harvest.stays, "Stop is not heard");
    assert_eq!((w.players[0].focus, w.players[0].focus_next), (focus, next), "Focus is not heard");
    assert!(!events.iter().any(|e| matches!(e, Event::Refused { player, .. } if *player == me)), "nothing is said back");
}

#[test]
fn an_order_names_at_most_400_units_none_twice_and_waits_a_minute_at_most() {
    let rules = sg_rules::rules();
    let mut w = sg_maps::start(&setup([People::Vit, People::Rig], false), &rules);
    let kind = rules.named("mule");
    let many: Vec<UnitId> =
        (0..450).map(|i| w.put(&rules, NewUnit::of(kind, PlayerId(0), Pos { x: 100 * ONE + i * ONE, y: 100 * ONE }))).collect();
    let named: Vec<UnitId> = many.iter().chain(many.iter()).copied().collect();
    let now = w.tick + 1;
    w.queue.push(Command { tick: now + 10, by: PlayerId(0), units: vec![], what: What::Stop });
    w.queue.push(Command { tick: w.tick + secs(120), by: PlayerId(0), units: vec![], what: What::Stop });
    w.now = vec![Command { tick: now, by: PlayerId(0), units: named, what: What::Stop }];
    crate::intake(&mut w);
    assert_eq!(w.now[0].units, many[..400], "the first 400 distinct, in the order given");
    assert_eq!(w.queue.len(), 1, "an order for two minutes on is dropped; one for ten ticks on is kept");
}

#[test]
fn a_side_given_to_the_computer_builds_and_is_given_back_with_an_empty_mind() {
    let rules = sg_rules::rules();
    let mut w = sg_maps::start(&setup([People::Rig, People::Brine], true), &rules);
    let me = PlayerId(0);
    let begun = |w: &World| w.minds.get(0).is_some_and(|m| m.begun);
    // Nobody speaks for side 0: whatever it makes, it makes as the computer.
    let made = |w: &mut World, until: u32| {
        let mut n = 0;
        while w.tick < until && w.over.is_none() {
            n += step(w, &rules).iter().filter(|e| matches!(e, Event::Made { player, .. } if *player == me)).count();
        }
        n
    };
    assert_eq!(made(&mut w, secs(30)), 0, "a person's side makes nothing by itself");
    assert!(!begun(&w));
    w.queue.push(Command { tick: w.tick + 1, by: me, units: vec![], what: What::Computer { on: true } });
    let until = w.tick + secs(240);
    assert!(made(&mut w, until) > 0, "the computer builds and makes units at once");
    assert!(w.player(me).computer.is_some() && begun(&w));
    let back = sg_maps::load(&sg_maps::save(&w)).expect("a save with a computer side loads");
    assert!(back.player(me).computer.is_some(), "the side is part of the save");
    w.queue.push(Command { tick: w.tick + 1, by: me, units: vec![], what: What::Computer { on: false } });
    step(&mut w, &rules);
    assert!(w.player(me).computer.is_none());
    assert!(!begun(&w), "the old mind is emptied: a return starts from nothing");
}

/// Every map for two or four players is a half turn of itself: tiles turn into their opposite tiles, and the middles of the
/// first two starts (a start is the middle of its main building, in tiles) add up to the size of the map. `chairs` (three
/// seats) and the missions are left out: three seats cannot turn into themselves.
#[test]
fn every_map_for_two_or_four_is_a_half_turn_of_itself() {
    let rules = sg_rules::rules();
    for level in sg_maps::levels().iter().filter(|l| l.seats == 2 || l.seats == 4) {
        let seats = (0..level.seats).map(|i| Seat { people: People::Rig, team: i, computer: Some(Skill::Even) }).collect();
        let w = sg_maps::start(&Setup { level: level.key.into(), seed: 1, seats }, &rules);
        let (wide, high) = (i32::from(w.map.wide), i32::from(w.map.high));
        for t in w.map.tiles() {
            let o = Tile::new((wide - 1 - i32::from(t.x)) as u8, (high - 1 - i32::from(t.y)) as u8);
            assert_eq!(format!("{:?}", w.map[t]), format!("{:?}", w.map[o]), "{} at {t:?}", level.key);
        }
        let (a, b) = (w.map.starts[0], w.map.starts[1]);
        assert_eq!((i32::from(a.x) + i32::from(b.x), i32::from(a.y) + i32::from(b.y)), (wide, high), "{} starts", level.key);
    }
}

/// A snapper that moults while its foe dies keeps the order until the moult is over, as `fight` leaves busy units alone: not a fault.
#[test]
fn a_moulting_snapper_keeps_an_order_for_a_dead_foe_without_a_fault() {
    let rules = sg_rules::rules();
    let (mut w, ids) = yard(&rules, &[("snapper", 0, 10, 10)]);
    let until = secs(60);
    if let Some(u) = w.units.get_mut(ids[0]) {
        u.orders = vec![Order::Attack(UnitId(9999))];
        u.brine.moult = Some(until);
        u.busy_until = until;
    }
    let mut watch = Watch::default();
    for tick in (10..secs(50)).step_by(10) {
        w.tick = tick;
        let said = watch.look(&w, &rules);
        assert!(said.iter().all(|s| !s.starts_with("dead order")), "at tick {tick}: {said:?}");
    }
}

/// A Mule that walks home with its box and does not move for 40 s is a fault, as a `Move` is: `Return` is an order to go.
#[test]
fn a_return_that_stands_still_is_reported() {
    let rules = sg_rules::rules();
    let (mut w, ids) = yard(&rules, &[("mule", 0, 10, 10)]);
    if let Some(u) = w.units.get_mut(ids[0]) {
        u.orders = vec![Order::Return];
        u.go = Go::To(Pos { x: 30 * ONE, y: 10 * ONE }, 0);
    }
    let mut watch = Watch::default();
    let mut said = Vec::new();
    for tick in (10..secs(50)).step_by(10) {
        w.tick = tick;
        said.extend(watch.look(&w, &rules));
    }
    assert!(said.iter().any(|s| s.starts_with("stands")), "{said:?}");
}
