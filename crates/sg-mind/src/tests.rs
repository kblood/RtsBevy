use super::*;
use crate::plans::{FEW, Goal, RAIDERS};

/// A flat land with a base in the north west and one start in the south east; one player of this people thinks, the other is a person.
fn land(people: People, skill: Skill) -> (World, Rules) {
    let rules = sg_rules::rules();
    let mut w = World { seed: 7, map: Map::new(64, 64), ..World::default() };
    w.map.starts = vec![Tile::new(12, 12), Tile::new(51, 51)];
    w.players = vec![Player { team: 1, ..Player::default() }, Player { people, computer: Some(skill), salt: 50, room: 12, ..Player::default() }];
    w.known = vec![Known { tiles: vec![1; 64 * 64], ..Known::default() }; 2];
    w.income = vec![Income::default(); 2];
    for x in 0..6 {
        let at = Tile::new(8 + x, 5);
        let id = w.fields.add(Field { good: Good::Salt, at, left: 1000, full: 1000, used_by: None });
        w.map[at].blocked = true;
        assert!(w.fields.get(id).is_some());
    }
    w.put(&rules, NewUnit::of(rules.main_of(people), PlayerId(1), middle_of(Tile::new(12, 12), (4, 4))));
    for x in 0..4 {
        w.put(&rules, NewUnit::of(rules.worker_of(people), PlayerId(1), Tile::new(10 + x, 8).middle()));
    }
    if people == People::Brine {
        let round: Vec<Tile> = w.map.tiles().filter(|t| t.far(Tile::new(12, 12)) < 80).collect();
        round.into_iter().for_each(|t| w.map[t].wet = true);
    }
    (w, rules)
}
/// All that is said in a whole beat.
fn thoughts(w: &mut World, rules: &Rules) -> Vec<Command> {
    let mut all = Vec::new();
    for _ in 0..secs(3) {
        w.begin();
        step(w, rules, &mut Vec::new());
        all.extend(w.queue.iter().filter(|c| c.tick == w.tick + 1).cloned());
    }
    all
}
fn put(w: &mut World, rules: &Rules, key: &str, player: u8, x: u8, y: u8) -> UnitId {
    let k = rules.named(key);
    let at = rules.kind(k).size.map_or(Tile::new(x, y).middle(), |s| middle_of(Tile::new(x, y), s));
    w.put(rules, NewUnit::of(k, PlayerId(player), at))
}

#[test]
fn plans_name_only_what_there_is() {
    let rules = sg_rules::rules();
    let is = |key: &str, p: People| rules.kinds.iter().any(|k| k.key == key && k.people == p);
    for p in People::ALL {
        assert!(plans::of(p).len() >= 2);
        assert!(is(plans::tower(p), p));
        for plan in plans::of(p) {
            assert!(plan.turn as usize <= plan.goals.len(), "{}", plan.name);
            for (key, _) in plan.early.iter().chain(plan.late) {
                assert!(is(key, p), "{}: {key}", plan.name);
            }
            for g in plan.goals {
                if let Goal::Have(key, _) = g {
                    assert!(is(key, p), "{}: {key}", plan.name);
                }
            }
        }
    }
    for key in FEW.iter().map(|f| f.0).chain(RAIDERS.iter().copied()) {
        assert!(People::ALL.iter().any(|p| is(key, *p)), "{key}");
    }
}

#[test]
fn begins_with_workers_and_then_builds() {
    for people in People::ALL {
        let (mut w, rules) = land(people, Skill::Even);
        let said = thoughts(&mut w, &rules);
        let worker = rules.worker_of(people);
        assert!(said.iter().any(|c| matches!(c.what, What::Make { kind, .. } if kind == worker)), "{people:?}");
        // Workers enough: now the first hall, and at a place that is allowed.
        let (mut w, rules) = land(people, Skill::Sharp);
        w.players[1].salt = 400;
        for x in 0..6 {
            w.put(&rules, NewUnit::of(worker, PlayerId(1), Tile::new(16 + x, 8).middle()));
        }
        let said = thoughts(&mut w, &rules);
        let built = said.iter().find_map(|c| if let What::Order { order: Order::Build(k, t), .. } = c.what { Some((k, t)) } else { None });
        let (kind, at) = built.unwrap_or_else(|| panic!("{people:?} builds nothing"));
        assert_eq!(sg_base::may_build(&w, &rules, PlayerId(1), kind, at), Ok(()));
        assert!(said.iter().all(|c| c.by == PlayerId(1) && w.own(c).len() == c.units.len()));
    }
}

#[test]
fn knows_nothing_it_has_not_seen() {
    for people in People::ALL {
        let (mut a, rules) = land(people, Skill::Sharp);
        put(&mut a, &rules, "rivet", 1, 14, 16);
        let mut b = a.clone();
        // An army right before the door that nobody has seen.
        for x in 0..12 {
            put(&mut b, &rules, "dozer", 0, 20 + x, 20);
        }
        put(&mut b, &rules, "yard", 0, 51, 51);
        a.begin();
        b.begin();
        assert_eq!(thoughts(&mut a, &rules), thoughts(&mut b, &rules), "{people:?}");
    }
}

#[test]
fn comes_home_when_somebody_attacks() {
    let (mut w, rules) = land(People::Rig, Skill::Even);
    let men: Vec<UnitId> = (0..6).map(|x| put(&mut w, &rules, "rivet", 1, 18 + x, 18)).collect();
    let foe = put(&mut w, &rules, "nipper", 0, 14, 5);
    if let Some(u) = w.units.get_mut(foe) {
        u.seen_by = PlayerId(1).bit();
    }
    let said = thoughts(&mut w, &rules);
    let there = Tile::new(14, 5).middle();
    let went = said.iter().any(|c| match c.what {
        What::Order { order: Order::AttackMove(p), .. } => p.dist(there) < 3 * ONE && c.units.iter().any(|u| men.contains(u)),
        _ => false,
    });
    assert!(went, "{said:?}");
}

#[test]
fn shards_are_fused_and_wrecks_started() {
    let (mut w, rules) = land(People::Vit, Skill::Even);
    put(&mut w, &rules, "crucible", 1, 18, 12);
    put(&mut w, &rules, "flint", 1, 20, 18);
    put(&mut w, &rules, "flint", 1, 21, 18);
    let said = thoughts(&mut w, &rules);
    assert!(said.iter().any(|c| matches!(c.what, What::Fuse(_)) && c.units.len() == 2), "{said:?}");

    let (mut w, rules) = land(People::Rig, Skill::Even);
    put(&mut w, &rules, "rivet", 1, 20, 18);
    w.known[1].tiles = vec![2; 64 * 64];
    let at = Tile::new(22, 20).middle();
    let wreck = Wreck { kind: rules.named("dozer"), player: PlayerId(0), at, face: at, hp: 50, salt: 60, since: 0, started: 0, by: None };
    let id = w.wrecks.add(wreck);
    let said = thoughts(&mut w, &rules);
    assert!(said.iter().any(|c| matches!(c.what, What::Order { order: Order::Man(x), .. } if x == id)), "{said:?}");
}

/// Goes out when it is strong, and says so to units of its own only.
#[test]
fn attacks_in_waves() {
    let (mut w, rules) = land(People::Rig, Skill::Sharp);
    for x in 0..9 {
        put(&mut w, &rules, "dozer", 1, 14 + x, 20);
    }
    w.tick = secs(600);
    let mut said = thoughts(&mut w, &rules);
    // The first thoughts only set the clock.
    w.minds[1].next = w.tick;
    said.extend(thoughts(&mut w, &rules));
    said.extend(thoughts(&mut w, &rules));
    let far = said.iter().any(|c| matches!(c.what, What::Order { order: Order::AttackMove(p), .. } if p.x > 26 * ONE));
    assert!(far && w.minds[1].attacking.is_some(), "{:?} {said:?}", w.minds[1]);
}

#[test]
fn probe() {
    let rules = sg_rules::rules();
    let seat = |people, team| Seat { people, team, computer: Some(Skill::Sharp) };
    let setup = Setup { level: "twinbay".into(), seed: 5, seats: vec![seat(People::Vit, 0), seat(People::Rig, 1)] };
    let mut w = sg_maps::start(&setup, &rules);
    while w.tick < secs(300) {
        sg_sim::step(&mut w, &rules);
        if w.tick % secs(30) == 0 && w.tick > secs(90) {
            let e = Eyes::look(&w, &rules, PlayerId(0), Skill::Sharp).unwrap();
            let main = rules.main_of(People::Vit);
            let m = &w.minds[0];
            let salt = e.fields().filter(|f| f.1.good == Good::Salt).count();
            let far = e.fields().filter(|f| f.1.good == Good::Salt && !crate::land::settled(&e, f.1.middle())).count();
            let sc: Vec<_> = e.mine.iter().filter(|x| x.1.mind.group == 3).map(|x| (x.1.at.tile(), x.1.orders.first().cloned())).collect();
            println!("P {} salt {} purse {:?} fields {salt} open {far} new {:?} half {:?} coming {} scouts {sc:?} avoid {}", w.tick / HZ, w.player(PlayerId(0)).salt, e.purse, crate::land::new_home(&e, m, main), crate::land::half_seen(&e, m).map(|p| p.tile()), e.coming(main), m.avoid.len());
        }
    }
}
